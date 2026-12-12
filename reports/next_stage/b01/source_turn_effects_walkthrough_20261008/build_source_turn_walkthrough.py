from __future__ import annotations

import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
CAPTURE_DIR = ROOT / "godot/reports/next_stage/b01/source_turn_effects_walkthrough_20261008"
CAPTURE_REPORT = CAPTURE_DIR / "capture_report.json"
BASE_DIR = ROOT / "reports/next_stage/b01/oneshot_walkthrough_2026-10-08"
BASE_VIDEO = ROOT / "reports/next_stage/b01/walkthrough_2026-10-07/jianghu_next_stage_walkthrough_2026-10-07_live_route_continuous_b01.mp4"
BASE_SRT = ROOT / "reports/next_stage/b01/walkthrough_2026-10-07/jianghu_next_stage_walkthrough_2026-10-07_live_route_continuous_b01.srt"
ONESHOT_VIDEO = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_oneshot_addendum.mp4"
ONESHOT_SRT = BASE_DIR / "oneshot_subtitles.srt"
FULL_VIDEO = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_current.mp4"
FULL_SRT = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.srt"
OLD_MANIFEST = BASE_DIR / "evidence_manifest.json"
OLD_README = BASE_DIR / "README.md"
VOICE = "en-US-AriaNeural"
RATE = "-6%"
PAUSE_SECONDS = 0.7
FPS = 30
ADDENDUM_VIDEO = OUT / "source_turn_effects_addendum.mp4"
ADDENDUM_AUDIO = OUT / "source_turn_narration.mp3"
ADDENDUM_SRT = OUT / "source_turn_subtitles.srt"
ADDENDUM_ASS = OUT / "source_turn_captions.ass"
MANIFEST = OUT / "evidence_manifest.json"
QA_DIR = OUT / "qa"

SEGMENTS = [
    {
        "image": "source_turn_opening.png",
        "caption": "B01 source-turn candidates • detached RT 3×3 fixture",
        "text": "This chapter reviews the detached B zero one source-turn candidate. The selected mapping uses thirty realtime ticks for each legacy turn. Godot's in-game viewport supplies every image, and the open three by three arena remains an isolated test fixture.",
    },
    {
        "image": "control_attempt_1.png",
        "caption": "Leiyin chance passes • meter 0 → 40 • effect resisted",
        "text": "The first Leiyin effect probe uses the source skill's ninety five hundred basis point chance and sixty tick duration. Its chance roll passes, and the Jin'gang meter rises from zero to forty. The effect is resisted because the candidate threshold is one hundred. This probe removes Qi cost, damage and cooldown so it only demonstrates the control gate.",
    },
    {
        "image": "control_attempt_2.png",
        "caption": "Leiyin chance passes • meter 40 → 80 • effect resisted",
        "text": "The second chance roll also passes. Jin'gang's meter moves from forty to eighty, still below the selected threshold, so the control effect remains resisted. These gain and threshold values are candidate tuning for the detached boss profile.",
    },
    {
        "image": "control_attempt_3.png",
        "caption": "Threshold reached • Leiyin accepted • meter resets to 0",
        "text": "The third chance roll passes and adds forty, reaching one hundred. This attempt applies the control effect, then resets the toughness meter to zero. The selected two legacy turn duration maps to sixty realtime ticks at the current thirty tick cadence.",
    },
    {
        "image": "source_turn_tick_30.png",
        "caption": "RT tick 30 • Qi +6 / +4 • Jin'gang meter 35 → 20",
        "text": "At tick thirty, Chen Yu gains six Qi and the detached Jin'gang candidate gains four. Jin'gang's control toughness decays by fifteen, from thirty five to twenty. The capture starts both Qi values below their caps so the source turn increase is visible.",
    },
    {
        "image": "source_turn_tick_60.png",
        "caption": "RT tick 60 • repeat Qi regeneration and meter decay",
        "text": "At tick sixty, the same per-turn effects run again: Chen Yu gains six Qi, Jin'gang gains four, and toughness decays another fifteen. These updates use the normal reducer path and do not draw from a new random stream.",
    },
    {
        "image": "source_turn_before_draft.png",
        "caption": "Turn effects run before a draft opens • source geometry stays blocked",
        "text": "The final probe places a draft opening on the same tick thirty boundary. Source-turn effects apply first, then the battle enters draft phase. This scripted detached trace does not establish timing feel or balance. Authoritative portal endpoints and inner alley walls are still missing, so world battle entry, save and settlement remain closed.",
    },
]


def run(args: list[str], cwd: Path = ROOT) -> str:
    completed = subprocess.run(args, cwd=cwd, check=True, text=True, capture_output=True)
    return completed.stdout.strip()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def duration(path: Path) -> float:
    return float(run([
        "ffprobe", "-v", "error", "-show_entries", "format=duration",
        "-of", "default=noprint_wrappers=1:nokey=1", str(path),
    ]))


def srt_time(seconds: float) -> str:
    millis = max(0, round(seconds * 1000))
    hours, remain = divmod(millis, 3_600_000)
    minutes, remain = divmod(remain, 60_000)
    whole, fraction = divmod(remain, 1000)
    return f"{hours:02d}:{minutes:02d}:{whole:02d},{fraction:03d}"


def ass_time(seconds: float) -> str:
    centiseconds = max(0, round(seconds * 100))
    hours, remain = divmod(centiseconds, 360_000)
    minutes, remain = divmod(remain, 6_000)
    whole, fraction = divmod(remain, 100)
    return f"{hours}:{minutes:02d}:{whole:02d}.{fraction:02d}"


def parse_srt_time(value: str) -> float:
    hours, minutes, seconds = value.split(":")
    whole, millis = seconds.split(",")
    return int(hours) * 3600 + int(minutes) * 60 + int(whole) + int(millis) / 1000


def combine_srt(base_srt: str, addendum_srt: str, offset: float) -> str:
    base_blocks = [block for block in re.split(r"\n\s*\n", base_srt.strip()) if block]
    new_blocks = [block for block in re.split(r"\n\s*\n", addendum_srt.strip()) if block]
    combined = list(base_blocks)
    for number, block in enumerate(new_blocks, start=len(base_blocks) + 1):
        lines = block.splitlines()
        start, end = lines[1].split(" --> ", maxsplit=1)
        lines[0] = str(number)
        lines[1] = f"{srt_time(parse_srt_time(start) + offset)} --> {srt_time(parse_srt_time(end) + offset)}"
        combined.append("\n".join(lines))
    return "\n\n".join(combined) + "\n"


def concat_videos(first: Path, second: Path, output: Path, temp_dir: Path) -> None:
    concat_file = temp_dir / f"{output.stem}_concat.txt"
    concat_file.write_text(
        f"file '{first.as_posix()}'\nfile '{second.as_posix()}'\n",
        encoding="utf-8",
    )
    try:
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
            "-safe", "0", "-i", str(concat_file), "-c", "copy", "-movflags", "+faststart",
            str(output),
        ])
    except subprocess.CalledProcessError:
        graph = (
            "[0:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v0];"
            "[1:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v1];"
            "[0:a]aresample=48000[a0];[1:a]aresample=48000[a1];"
            "[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]"
        )
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(first),
            "-i", str(second), "-filter_complex", graph, "-map", "[v]", "-map", "[a]",
            "-c:v", "libx264", "-preset", "medium", "-crf", "19", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "160k", "-ar", "48000", "-movflags", "+faststart",
            str(output),
        ])


def prepare_narration() -> tuple[list[dict[str, object]], float]:
    edge_tts = shutil.which("edge-tts")
    if not edge_tts:
        raise SystemExit("edge-tts is required to prepare the source-turn narration.")
    narration_dir = OUT / "narration"
    narration_dir.mkdir(parents=True, exist_ok=True)
    prepared: list[dict[str, object]] = []
    elapsed = 0.0
    for index, segment in enumerate(SEGMENTS, start=1):
        audio = narration_dir / f"scene_{index:02d}.mp3"
        text_path = narration_dir / f"scene_{index:02d}.txt"
        text = str(segment["text"])
        if not audio.is_file() or not text_path.is_file() or text_path.read_text(encoding="utf-8") != text:
            run([
                edge_tts, "--voice", VOICE, f"--rate={RATE}", "--text", text,
                "--write-media", str(audio),
            ])
            text_path.write_text(text, encoding="utf-8")
        speech_seconds = duration(audio)
        slide_seconds = speech_seconds + PAUSE_SECONDS
        item = {
            "index": index,
            "image": str(segment["image"]),
            "caption": str(segment["caption"]),
            "transcript": text,
            "audio_file": str(audio.relative_to(ROOT)).replace("\\", "/"),
            "audio_duration_seconds": round(speech_seconds, 3),
            "slide_duration_seconds": round(slide_seconds, 3),
            "start_seconds": round(elapsed, 3),
            "end_seconds": round(elapsed + speech_seconds, 3),
        }
        prepared.append(item)
        elapsed += slide_seconds
    return prepared, elapsed


def main() -> None:
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    if capture.get("errors"):
        raise SystemExit("Godot source-turn capture report contains errors.")
    if not BASE_VIDEO.is_file() or not BASE_SRT.is_file() or not ONESHOT_VIDEO.is_file() or not ONESHOT_SRT.is_file():
        raise SystemExit("The original B01 walkthrough and one-shot chapter inputs are required.")

    prepared, timeline = prepare_narration()
    srt_blocks: list[str] = []
    ass_events: list[str] = []
    for item in prepared:
        # Word-wrap the transcript so each cue is readable in a subtitle player.
        words = str(item["transcript"]).split()
        lines: list[str] = []
        line = ""
        for word in words:
            if line and len(line) + len(word) + 1 > 76:
                lines.append(line)
                line = word
            else:
                line = f"{line} {word}".strip()
        if line:
            lines.append(line)
        start = float(item["start_seconds"])
        end = float(item["end_seconds"]) + 0.35
        srt_blocks.append(f"{item['index']}\n{srt_time(start)} --> {srt_time(end)}\n" + "\n".join(lines))
        caption = str(item["caption"])
        ass_events.append(
            f"Dialogue: 0,{ass_time(start)},{ass_time(end)},Default,,0,0,0,,"
            f"{{\\an2\\pos(640,674)}}{caption}"
        )
    ADDENDUM_SRT.write_text("\n\n".join(srt_blocks) + "\n", encoding="utf-8")
    ass_header = """[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 720
ScaledBorderAndShadow: yes
WrapStyle: 2

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Arial,22,&H00FFFFFF,&H000000FF,&H00000000,&H99000000,1,0,3,1,0,2,64,64,0,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    ADDENDUM_ASS.write_text(ass_header + "\n".join(ass_events) + "\n", encoding="utf-8")

    audio_inputs: list[str] = []
    audio_filters: list[str] = []
    for index, item in enumerate(prepared):
        audio_inputs.extend(["-i", str(ROOT / str(item["audio_file"]))])
        speech = float(item["audio_duration_seconds"])
        audio_filters.append(
            f"[{index}:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
            f"apad=pad_dur={PAUSE_SECONDS},atrim=duration={speech + PAUSE_SECONDS:.3f},"
            f"asetpts=PTS-STARTPTS[a{index}]"
        )
    audio_labels = "".join(f"[a{index}]" for index in range(len(prepared)))
    audio_filters.append(f"{audio_labels}concat=n={len(prepared)}:v=0:a=1[narration]")
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *audio_inputs,
        "-filter_complex", ";".join(audio_filters), "-map", "[narration]",
        "-c:a", "libmp3lame", "-b:a", "160k", str(ADDENDUM_AUDIO),
    ])

    concat_file = OUT / "slides.ffconcat"
    slide_lines = ["ffconcat version 1.0"]
    for item in prepared:
        image = CAPTURE_DIR / str(item["image"])
        if not image.is_file():
            raise SystemExit(f"Godot viewport capture is missing: {image}")
        slide_lines.extend([
            f"file '{image.as_posix()}'",
            f"duration {float(item['slide_duration_seconds']):.3f}",
        ])
    final_image = CAPTURE_DIR / str(prepared[-1]["image"])
    slide_lines.append(f"file '{final_image.as_posix()}'")
    concat_file.write_text("\n".join(slide_lines) + "\n", encoding="utf-8")
    subtitles_path = ADDENDUM_ASS.relative_to(ROOT).as_posix()
    video_filter = f"fps=30,scale=1280:720:flags=lanczos,setsar=1,subtitles=filename={subtitles_path}"
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
        "-safe", "0", "-i", str(concat_file), "-i", str(ADDENDUM_AUDIO),
        "-vf", video_filter, "-map", "0:v:0", "-map", "1:a:0", "-t", f"{timeline:.3f}",
        "-r", str(FPS), "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-ar", "48000",
        "-movflags", "+faststart", str(ADDENDUM_VIDEO),
    ])
    concat_file.unlink(missing_ok=True)
    QA_DIR.mkdir(exist_ok=True)
    review_times = [2.0, 30.0, 60.0, max(0.0, timeline - 3.0)]
    video_review_frames: list[dict[str, object]] = []
    for index, review_time in enumerate(review_times, start=1):
        frame = QA_DIR / f"final_chapter_frame_{index}.jpg"
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-ss",
            f"{review_time:.3f}", "-i", str(ADDENDUM_VIDEO), "-frames:v", "1",
            "-q:v", "2", str(frame),
        ])
        video_review_frames.append({
            "file": str(frame.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(frame),
            "playback_seconds": round(review_time, 3),
        })

    original_srt = combine_srt(
        BASE_SRT.read_text(encoding="utf-8"),
        ONESHOT_SRT.read_text(encoding="utf-8"),
        duration(BASE_VIDEO),
    )
    addendum_srt = ADDENDUM_SRT.read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory(prefix="jianghu_b01_source_turn_") as temp_dir:
        base_copy = Path(temp_dir) / "base_walkthrough.mp4"
        concat_videos(BASE_VIDEO, ONESHOT_VIDEO, base_copy, Path(temp_dir))
        base_duration = duration(base_copy)
        concat_videos(base_copy, ADDENDUM_VIDEO, FULL_VIDEO, Path(temp_dir))
    combined_srt = combine_srt(original_srt, addendum_srt, base_duration)
    FULL_SRT.write_text(combined_srt, encoding="utf-8")

    source_paths = [
        CAPTURE_REPORT,
        OUT / "build_source_turn_walkthrough.py",
        OUT / "README.md",
        ROOT / "godot/reports/next_stage/b01/b01_source_turn_effects_capture_probe.gd",
        ROOT / "godot/reports/next_stage/b01/b01_source_turn_effects_capture_probe.tscn",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_battle_step.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_ruleset_def.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_scenario_def.gd",
        ROOT / "godot/tests/unit/test_rt_b01_jingang_source_statline.gd",
        ROOT / "godot/tests/unit/test_world_sparring_mapper.gd",
        ROOT / "godot/game/battle/world_sparring_mapper.gd",
    ]
    manifest = {
        "schema": "jianghu.b01.source_turn_walkthrough.v1",
        "candidate_only": True,
        "capture_method": capture.get("capture_method"),
        "source_turn_cadence_rt_ticks": capture.get("legacy_turn_ticks"),
        "narration_engine": "Microsoft Edge TTS via edge-tts",
        "voice": VOICE,
        "rate": RATE,
        "captures": capture.get("captures", []),
        "video_review_frames": video_review_frames,
        "control_attempts": capture.get("control_attempts", []),
        "source_turns": capture.get("source_turns", []),
        "limitations": capture.get("limitations", []),
        "narration_segments": prepared,
        "addendum": {
            "video": str(ADDENDUM_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "video_sha256": sha256(ADDENDUM_VIDEO),
            "duration_seconds": round(duration(ADDENDUM_VIDEO), 3),
            "audio": str(ADDENDUM_AUDIO.relative_to(ROOT)).replace("\\", "/"),
            "audio_sha256": sha256(ADDENDUM_AUDIO),
            "subtitles": str(ADDENDUM_SRT.relative_to(ROOT)).replace("\\", "/"),
            "subtitles_sha256": sha256(ADDENDUM_SRT),
        },
        "full_walkthrough": {
            "video": str(FULL_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "video_sha256": sha256(FULL_VIDEO),
            "duration_seconds": round(duration(FULL_VIDEO), 3),
            "combined_subtitles": str(FULL_SRT.relative_to(ROOT)).replace("\\", "/"),
            "combined_subtitles_sha256": sha256(FULL_SRT),
            "addendum_start_seconds": round(base_duration, 3),
            "appended_addendum": str(ADDENDUM_VIDEO.relative_to(ROOT)).replace("\\", "/"),
        },
        "source_sha256": {
            str(path.relative_to(ROOT)).replace("\\", "/"): sha256(path)
            for path in source_paths
        },
    }
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    old_manifest = json.loads(OLD_MANIFEST.read_text(encoding="utf-8"))
    old_manifest["full_walkthrough"] = {
        **old_manifest.get("full_walkthrough", {}),
        "path": manifest["full_walkthrough"]["video"],
        "sha256": manifest["full_walkthrough"]["video_sha256"],
        "duration_seconds": manifest["full_walkthrough"]["duration_seconds"],
        "subtitle_path": manifest["full_walkthrough"]["combined_subtitles"],
        "subtitle_sha256": manifest["full_walkthrough"]["combined_subtitles_sha256"],
        "source_turn_addendum": manifest["addendum"]["video"],
    }
    old_manifest["source_turn_follow_up"] = {
        "manifest": str(MANIFEST.relative_to(ROOT)).replace("\\", "/"),
        "manifest_sha256": sha256(MANIFEST),
        "candidate_only": True,
        "capture_method": capture.get("capture_method"),
    }
    OLD_MANIFEST.write_text(json.dumps(old_manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    readme = OLD_README.read_text(encoding="utf-8")
    marker = "\n## Source-turn follow-up — 2026-10-08\n"
    if marker not in readme:
        readme += marker + (
            "\nThe [source-turn chapter](../source_turn_effects_walkthrough_20261008/source_turn_effects_addendum.mp4) "
            "adds Edge TTS narration, burned-in captions and a transcript to the full walkthrough. It shows "
            "the detached Leiyin toughness threshold and the selected thirty RT tick source-turn cadence. "
            "All seven frames come from Godot's in-game viewport. The [chapter report](../source_turn_effects_walkthrough_20261008/evidence_manifest.json) "
            "records effect-only probe limits and keeps B01 world entry blocked on source topology.\n"
        )
    readme = readme.replace(
        "jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.mp4",
        FULL_VIDEO.name,
    )
    OLD_README.write_text(readme, encoding="utf-8")
    print(json.dumps(manifest, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
