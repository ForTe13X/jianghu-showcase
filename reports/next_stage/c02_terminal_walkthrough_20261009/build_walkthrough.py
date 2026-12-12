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
from PIL import Image


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[2]
CAPTURE_DIR = ROOT / "godot/reports/next_stage/c02_terminal_walkthrough_20261009"
CAPTURE_REPORT = CAPTURE_DIR / "capture_report.json"
VIDEO_PATH = OUT / "jianghu_c02_control_modes_walkthrough.mp4"
AUDIO_PATH = OUT / "narration_en-US-AriaNeural.mp3"
RAW_AUDIO_PATH = OUT / "_narration_unadjusted.mp3"
SRT_PATH = OUT / "subtitles_en.srt"
CAPTIONS_PATH = OUT / "captions_en.ass"
MANIFEST_PATH = OUT / "walkthrough_manifest.json"
SCENE_TEST_LOG_PATH = ROOT / "godot/reports/next_stage/c02_terminal_walkthrough_20261009/c02_focused_gut_20261009.log"
NARRATION_DIR = OUT / "narration"
QA_DIR = OUT / "qa"
VOICE = "en-US-AriaNeural"
RATE = "-4%"
FPS = 30

SEGMENTS = [
    {
        "kind": "opening",
        "text": (
            "This is the C zero two realtime training encounter, loaded from its normal scenario and "
            "played at the standard engine speed. Chen Yu begins in automatic mode with one companion "
            "against three opponents: a blade fighter, an archer, and a net user. The board keeps all five "
            "combatants visible, so the player can read the group fight as one encounter."
        ),
    },
    {
        "kind": "manual_takeover",
        "text": (
            "The first M input hands Chen Yu from auto to manual. The battle keeps its existing identity, "
            "health, movement, cards, and random streams while the player view stays attached to hero. "
            "This change affects who supplies later commands. It does not create a replacement character "
            "or restart the encounter."
        ),
    },
    {
        "kind": "manual_move",
        "text": (
            "D gives Chen Yu a real one-cell manual move through the scene input path. The movement state "
            "stays committed when the next M input changes the hero to assist. The companion continues "
            "with its own policy, while the player view remains attached to Chen Yu."
        ),
    },
    {
        "kind": "assist_takeover",
        "text": (
            "The next M input returns the same hero from assist to automatic control. The mode label records "
            "the full auto, manual, assist, auto cycle, and the encounter keeps its original battle identity. "
            "The direct capture driver advances the BattleSession at two simulation ticks for each 30 fps "
            "movie frame, keeping the combat clock at 60 ticks per second."
        ),
    },
    {
        "kind": "automatic_restored",
        "text": (
            "The fight keeps moving after control returns to auto. The blade fighter closes the gap, the "
            "archer threatens from range, and the net user contests space. Chen Yu and the companion fight "
            "the group together; their health, poise, action states, and prepared cards update in the same "
            "live battle scene."
        ),
    },
    {
        "kind": "continued_combat",
        "text": (
            "When the reducer reports a player win, Godot saves a screenshot from the rendered game viewport. "
            "The capture then restarts the same factory scenario after the result has remained visible for "
            "five seconds. Each reported round includes its start state, terminal frame, and terminal state."
        ),
    },
    {
        "kind": "scene_regression_and_capture_limit",
        "text": (
            "The focused BattleSession regression independently checks the same takeover and manual move "
            "route to player win. The movie capture also records its own terminal rounds and in-game "
            "screenshots. Together they show scene and reducer outcomes without claiming ordinary human play."
        ),
    },
    {
        "kind": "evidence_limits",
        "text": (
            "This is a scripted isolated lab encounter captured through Godot Movie Maker. The capture "
            "driver advances the live scene directly at a fixed tick rate, so the clip is not an ordinary "
            "keyboard or controller playtest. It does not enter a production world battle, modify a canonical "
            "save, run settlement or rewards, or establish combat balance."
        ),
    },
]


def run(args: list[str], *, cwd: Path = OUT) -> bytes:
    result = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    if result.returncode:
        raise RuntimeError(
            f"command failed ({result.returncode}): {args[0]}\n"
            f"{result.stderr.decode('utf-8', errors='replace')[-4000:]}"
        )
    return result.stdout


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


async def synthesize_segments(paths: list[Path]) -> None:
    for segment, path in zip(SEGMENTS, paths, strict=True):
        await edge_tts.Communicate(segment["text"], voice=VOICE, rate=RATE).save(str(path))


def validate_capture(capture: dict, raw_video: Path) -> tuple[dict, float]:
    if capture.get("evidence_type") != "godot_viewport_c02_mixed_control_terminal_walkthrough":
        raise RuntimeError("Godot report is not the expected C02 walkthrough capture")
    if capture.get("capture_errors"):
        raise RuntimeError(f"Godot capture report contains errors: {capture['capture_errors']}")
    if capture.get("engine_time_scale") != 1.0:
        raise RuntimeError("Godot capture did not use normal engine time scale")
    if capture.get("movie_fps") != FPS or capture.get("movie_frame_target") != capture.get("duration_seconds", 0) * FPS:
        raise RuntimeError("Godot report does not pin the expected fixed-FPS movie run")
    if capture.get("simulation_ticks_per_video_frame") != 2:
        raise RuntimeError("Godot capture did not advance the BattleSession at the declared 60 Hz rate")

    expected = [
        "mode_auto_to_manual",
        "manual_move",
        "mode_manual_to_assist",
        "mode_assist_to_auto",
    ]
    events = capture.get("mode_and_action_inputs", [])
    first_round_events = events[:4]
    if [event.get("event") for event in first_round_events] != expected:
        raise RuntimeError("C02 input trace is incomplete or out of order")
    if any(not event.get("accepted_by_scene", False) for event in first_round_events):
        raise RuntimeError("A C02 mode or manual-move input was not accepted")
    if not bool(events[1]["after"].get("is_moving", False)):
        raise RuntimeError("The manual grid-move input did not start a scene movement")
    modes = [first_round_events[0]["before"].get("control_mode")] + [
        event["after"].get("control_mode")
        for event in first_round_events if event.get("event", "").startswith("mode_")]
    if modes != ["auto", "manual", "assist", "auto"]:
        raise RuntimeError(f"Unexpected control-mode sequence: {modes}")
    if any(event.get("after", {}).get("hero_id") != "hero"
           or not event.get("after", {}).get("player_view_bound_to_hero", False)
           for event in first_round_events):
        raise RuntimeError("Player identity or view binding changed during the input sequence")

    wins = [round_state for round_state in capture.get("rounds", [])
            if round_state.get("terminal_result") == "player_win"]
    terminal_images = [milestone for milestone in capture.get("milestones", [])
                       if "terminal_result" in milestone.get("name", "")
                       and milestone.get("state", {}).get("terminal_result") == "player_win"]
    if len(wins) < 3 or len(terminal_images) < 3:
        raise RuntimeError("The 180-second Godot capture needs at least three recorded player-win scenes")

    media = probe(raw_video)
    video_stream = next((stream for stream in media["streams"] if stream.get("codec_type") == "video"), None)
    if video_stream is None or video_stream.get("width") != 1280 or video_stream.get("height") != 720:
        raise RuntimeError("Godot Movie Maker source is not 1280x720 video")
    if video_stream.get("r_frame_rate") != "30/1":
        raise RuntimeError(f"Unexpected Godot Movie Maker rate: {video_stream.get('r_frame_rate')}")
    if abs(float(media["format"]["duration"]) - float(capture["duration_seconds"])) > 2:
        raise RuntimeError("Godot movie duration differs materially from the requested capture")
    return media, float(media["format"]["duration"])


def make_srt(segment_durations: list[float], tempo_factor: float) -> str:
    blocks = []
    offset = 0.0
    for index, (segment, source_duration) in enumerate(zip(SEGMENTS, segment_durations, strict=True), start=1):
        adjusted_duration = source_duration / tempo_factor
        blocks.append(
            f"{index}\n{srt_time(offset)} --> {srt_time(offset + adjusted_duration)}\n{segment['text']}"
        )
        offset += adjusted_duration
    return "\n\n".join(blocks) + "\n"


def caption_chunks(text: str, max_chars: int = 125) -> list[str]:
    chunks = []
    for sentence in re.split(r"(?<=[.!?])\s+", text.strip()):
        words = sentence.split()
        part_count = max(1, (len(sentence) + max_chars - 1) // max_chars)
        start = 0
        for part_index in range(part_count):
            groups_left = part_count - part_index
            if groups_left == 1:
                chunks.append(" ".join(words[start:]))
                break
            remaining_chars = sum(map(len, words[start:])) + len(words[start:]) - 1
            target_chars = remaining_chars / groups_left
            best_end = start + 1
            best_distance = float("inf")
            for end in range(start + 1, len(words) - groups_left + 2):
                candidate_chars = sum(map(len, words[start:end])) + end - start - 1
                if candidate_chars > max_chars:
                    break
                distance = abs(candidate_chars - target_chars)
                if distance < best_distance:
                    best_end = end
                    best_distance = distance
            chunks.append(" ".join(words[start:best_end]))
            start = best_end
    return chunks


def ass_time(seconds: float) -> str:
    centiseconds = max(0, int(round(seconds * 100)))
    hours, remainder = divmod(centiseconds, 360_000)
    minutes, remainder = divmod(remainder, 6_000)
    whole, fraction = divmod(remainder, 100)
    return f"{hours}:{minutes:02d}:{whole:02d}.{fraction:02d}"


def make_ass(segment_durations: list[float], tempo_factor: float) -> str:
    lines = [
        "[Script Info]",
        "Title: Jianghu C02 completed control-mode walkthrough captions",
        "ScriptType: v4.00+",
        "PlayResX: 1280",
        "PlayResY: 720",
        "WrapStyle: 2",
        "ScaledBorderAndShadow: yes",
        "",
        "[V4+ Styles]",
        "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding",
        "Style: Default,Arial,18,&H00F7F1E5,&H000000FF,&H00101010,&H800B0E12,0,0,0,0,100,100,0,0,1,2,0,8,30,30,0,1",
        "",
        "[Events]",
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text",
    ]
    offset = 0.0
    for segment, source_duration in zip(SEGMENTS, segment_durations, strict=True):
        segment_duration = source_duration / tempo_factor
        chunks = caption_chunks(segment["text"])
        weights = [max(1, len(chunk.split())) for chunk in chunks]
        total_weight = sum(weights)
        chunk_start = offset
        for chunk, weight in zip(chunks, weights, strict=True):
            chunk_end = chunk_start + segment_duration * weight / total_weight
            text = chunk.replace("{", "\\{").replace("}", "\\}")
            lines.append(
                f"Dialogue: 0,{ass_time(chunk_start)},{ass_time(chunk_end)},Default,,0,0,0,,{{\\an8\\pos(640,43)}}{text}"
            )
            chunk_start = chunk_end
        offset += segment_duration
    return "\n".join(lines) + "\n"


def compose_audio(paths: list[Path], target_duration: float) -> tuple[list[float], float]:
    durations = [duration(path) for path in paths]
    concat_path = OUT / "_audio_concat.txt"
    concat_path.write_text("".join(f"file '{path.as_posix()}'\n" for path in paths), encoding="utf-8")
    try:
        run([
            shutil.which("ffmpeg") or "ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0",
            "-i", str(concat_path), "-c:a", "libmp3lame", "-q:a", "3", str(RAW_AUDIO_PATH),
        ])
    finally:
        concat_path.unlink(missing_ok=True)

    source_duration = duration(RAW_AUDIO_PATH)
    tempo_factor = source_duration / target_duration
    if not 0.75 <= tempo_factor <= 1.25:
        raise RuntimeError(
            f"Narration duration {source_duration:.1f}s needs an unsafe timing adjustment "
            f"for {target_duration:.1f}s video; revise the narration length."
        )
    run([
        shutil.which("ffmpeg") or "ffmpeg", "-y", "-loglevel", "error", "-i", str(RAW_AUDIO_PATH),
        "-filter:a", f"atempo={tempo_factor:.6f},apad=pad_dur=1", "-t", f"{target_duration:.3f}",
        "-c:a", "libmp3lame", "-q:a", "3", str(AUDIO_PATH),
    ])
    return durations, tempo_factor


def encode_video(raw_video: Path, target_duration: float) -> None:
    temporary_video = OUT / "_walkthrough_with_captions.mp4"
    video_filter = "ass=filename=captions_en.ass"
    run([
        shutil.which("ffmpeg") or "ffmpeg", "-y", "-loglevel", "error", "-i", str(raw_video), "-i", str(AUDIO_PATH),
        "-map", "0:v:0", "-map", "1:a:0", "-vf", video_filter, "-t", f"{target_duration:.3f}",
        "-r", str(FPS), "-c:v", "libx264", "-preset", "medium", "-crf", "21", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart", "-metadata",
        "title=Jianghu C02 completed control-mode walkthrough", str(temporary_video),
    ])
    temporary_video.replace(VIDEO_PATH)


def capture_qa_frames() -> list[dict]:
    QA_DIR.mkdir(parents=True, exist_ok=True)
    media_duration = duration(VIDEO_PATH)
    marks = [2, 8, 15, 45, 90, min(145, media_duration - 1)]
    result = []
    for index, timestamp in enumerate(marks, start=1):
        output = QA_DIR / f"frame_{index:02d}_{timestamp:03d}s.jpg"
        run([
            shutil.which("ffmpeg") or "ffmpeg", "-y", "-loglevel", "error", "-ss", str(timestamp),
            "-i", str(VIDEO_PATH), "-frames:v", "1", "-q:v", "2", str(output),
        ])
        result.append({"path": output.name, "time_seconds": timestamp, "sha256": sha256(output)})
    return result


def capture_milestone_images(capture: dict) -> list[dict]:
    result = []
    for milestone in capture.get("milestones", []):
        path = CAPTURE_DIR / milestone["file"]
        if not path.is_file():
            raise FileNotFoundError(f"in-game milestone image is missing: {path}")
        with Image.open(path) as image:
            dimensions = [image.width, image.height]
        if dimensions != [1280, 720]:
            raise RuntimeError(f"milestone image has unexpected dimensions: {path.name} {dimensions}")
        result.append({
            "path": str(path.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(path),
            "dimensions": dimensions,
            "milestone": milestone["name"],
            "round": milestone.get("round", 1),
        })
    if not result:
        raise RuntimeError("Godot capture report contains no milestone screenshots")
    return result


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--input-video", type=Path, help="Godot Movie Maker AVI source")
    parser.add_argument("--synthesize-only", action="store_true", help="Generate Edge TTS segment audio only")
    args = parser.parse_args()

    OUT.mkdir(parents=True, exist_ok=True)
    NARRATION_DIR.mkdir(parents=True, exist_ok=True)
    narration_paths = [NARRATION_DIR / f"scene_{index:02d}.mp3" for index in range(1, len(SEGMENTS) + 1)]
    asyncio.run(synthesize_segments(narration_paths))
    segment_durations = [duration(path) for path in narration_paths]
    if args.synthesize_only:
        print(json.dumps({"voice": VOICE, "rate": RATE, "segment_seconds": segment_durations,
                          "total_seconds": round(sum(segment_durations), 3)}, indent=2))
        return
    if args.input_video is None:
        raise RuntimeError("provide --input-video with the Godot Movie Maker capture")

    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    raw_video = args.input_video.resolve()
    if not raw_video.is_file():
        raise FileNotFoundError(raw_video)
    mismatches = []
    for relative_path, expected_hash in capture.get("source_sha256", {}).items():
        source_path = ROOT / "godot" / relative_path
        if not source_path.is_file() or sha256(source_path) != expected_hash:
            mismatches.append(relative_path)
    if mismatches:
        raise RuntimeError(f"capture source hash mismatch: {', '.join(mismatches)}")
    scene_test_log = SCENE_TEST_LOG_PATH.read_text(encoding="utf-8-sig")
    scene_test_plain = re.sub(r"\x1b\[[0-9;]*m", "", scene_test_log)
    scene_result = re.search(
        r"C02 BattleSession completion: result=(\w+) tick=(\d+) stepped=(\d+)", scene_test_plain)
    if "All tests passed!" not in scene_test_plain or scene_result is None \
            or scene_result.group(1) != "player_win":
        raise RuntimeError("focused C02 GUT log does not prove the BattleSession scene reached player_win")

    def suite_count(label: str) -> int:
        match = re.search(rf"^{re.escape(label)}\s+(\d+)$", scene_test_plain, re.MULTILINE)
        if match is None:
            raise RuntimeError(f"focused C02 GUT log has no {label} summary")
        return int(match.group(1))

    focused_suite = {
        "scripts": suite_count("Scripts"),
        "tests": suite_count("Tests"),
        "passing_tests": suite_count("Passing Tests"),
        "assertions": suite_count("Asserts"),
    }
    if focused_suite["scripts"] != 7 or focused_suite["tests"] != 8 \
            or focused_suite["passing_tests"] != focused_suite["tests"]:
        raise RuntimeError(f"focused C02 test suite is incomplete or failing: {focused_suite}")
    milestone_images = capture_milestone_images(capture)
    media, target_duration = validate_capture(capture, raw_video)
    audio_segment_durations, tempo_factor = compose_audio(narration_paths, target_duration)
    SRT_PATH.write_text(make_srt(audio_segment_durations, tempo_factor), encoding="utf-8")
    CAPTIONS_PATH.write_text(make_ass(audio_segment_durations, tempo_factor), encoding="utf-8")
    encode_video(raw_video, target_duration)
    final_media = probe(VIDEO_PATH)
    video_stream = next(stream for stream in final_media["streams"] if stream.get("codec_type") == "video")
    audio_stream = next(stream for stream in final_media["streams"] if stream.get("codec_type") == "audio")
    if video_stream.get("width") != 1280 or video_stream.get("height") != 720:
        raise RuntimeError("final walkthrough dimensions changed during encoding")
    if audio_stream.get("codec_name") != "aac":
        raise RuntimeError("final walkthrough does not contain AAC narration audio")
    if abs(float(final_media["format"]["duration"]) - target_duration) > 0.2:
        raise RuntimeError("final walkthrough duration differs from the Godot capture")

    qa_frames = capture_qa_frames()
    source_movie_info = {
        "path": str(raw_video),
        "sha256": sha256(raw_video),
        "sha256_was_recorded_by_godot": False,
        "duration_seconds": round(float(media["format"]["duration"]), 3),
        "size_bytes": int(media["format"]["size"]),
        "video_stream": next(stream for stream in media["streams"] if stream.get("codec_type") == "video"),
    }
    manifest = {
        "schema_version": 1,
        "evidence_type": "godot_movie_maker_c02_mixed_control_terminal_walkthrough_with_edge_tts_and_burned_subtitles",
        "source_revision": capture["source_revision"],
        "capture_report": {
            "path": str(CAPTURE_REPORT.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(CAPTURE_REPORT),
            "unmodified_godot_report": {
                "path": str((CAPTURE_DIR / "capture_report_godot_raw.json").relative_to(ROOT)).replace("\\", "/"),
                "sha256": sha256(CAPTURE_DIR / "capture_report_godot_raw.json"),
            },
            "report_reconciliation": capture.get("report_reconciliation", ""),
            "capture_method": capture["capture_method"],
            "input_route": capture["input_route"],
            "engine_time_scale": capture["engine_time_scale"],
            "viewport_resolution": capture["viewport_resolution"],
            "movie_fps": capture["movie_fps"],
            "movie_frame_target": capture["movie_frame_target"],
            "simulation_ticks_per_video_frame": capture["simulation_ticks_per_video_frame"],
            "simulation_ticks_advanced": capture["simulation_ticks_advanced"],
            "terminal_round_count": capture["terminal_round_count"],
            "final_state": capture["final_state"],
            "input_events": capture["mode_and_action_inputs"],
            "milestones": capture["milestones"],
            "capture_errors": capture["capture_errors"],
            "source_sha256": capture["source_sha256"],
        },
        "source_movie": source_movie_info,
        "duration_seconds": round(float(final_media["format"]["duration"]), 3),
        "width": video_stream["width"],
        "height": video_stream["height"],
        "fps": FPS,
        "frame_count": int(video_stream.get("nb_frames", 0)),
        "voice": VOICE,
        "edge_tts_rate": RATE,
        "audio_tempo_factor": round(tempo_factor, 6),
        "audio_duration_seconds": round(duration(AUDIO_PATH), 3),
        "video": {"path": VIDEO_PATH.name, "sha256": sha256(VIDEO_PATH)},
        "audio": {"path": AUDIO_PATH.name, "sha256": sha256(AUDIO_PATH)},
        "transcript": {"path": SRT_PATH.name, "sha256": sha256(SRT_PATH), "full_text": True},
        "captions": {"path": CAPTIONS_PATH.name, "sha256": sha256(CAPTIONS_PATH), "burned_in": True,
                     "placement": "single-line, top center at y=43 to keep the battle board visible",
                     "cue_timing": "sentence chunks are split to one line and timed by word count within each synthesized segment"},
        "narration_segments": [
            {"index": index, "kind": segment["kind"], "duration_seconds": round(segment_duration, 3),
             "text": segment["text"]}
            for index, (segment, segment_duration) in enumerate(zip(SEGMENTS, audio_segment_durations, strict=True), start=1)
        ],
        "milestone_images": milestone_images,
        "qa_frames": qa_frames,
        "limits": capture["limits"],
        "separate_scene_regression": {
            "path": "godot/tests/unit/test_rt_c02_scene_terminal_completion.gd",
            "result": scene_result.group(1),
            "combat_tick": int(scene_result.group(2)),
            "stepped_ticks": int(scene_result.group(3)),
            "capture_method": "headless GUT scene regression; no framebuffer screenshot",
            "test_log": {
                "path": str(SCENE_TEST_LOG_PATH.relative_to(ROOT)).replace("\\", "/"),
                "sha256": sha256(SCENE_TEST_LOG_PATH),
            },
        },
        "focused_test_suite": focused_suite,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    RAW_AUDIO_PATH.unlink(missing_ok=True)
    print(json.dumps({
        "video": str(VIDEO_PATH),
        "duration_seconds": manifest["duration_seconds"],
        "audio_seconds": manifest["audio_duration_seconds"],
        "frames": manifest["frame_count"],
        "voice": VOICE,
        "tempo_factor": manifest["audio_tempo_factor"],
        "video_sha256": manifest["video"]["sha256"],
    }, indent=2))


if __name__ == "__main__":
    main()
