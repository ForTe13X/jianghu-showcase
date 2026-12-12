from __future__ import annotations

import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
CAPTURE_DIR = ROOT / "godot/reports/next_stage/b01/world_duel_source_qi_20261008"
CAPTURE_REPORT = CAPTURE_DIR / "capture_report.json"
CONTINUOUS_REPORT = CAPTURE_DIR / "continuous_capture_report.json"
BASE_DIR = ROOT / "reports/next_stage/b01/oneshot_walkthrough_2026-10-08"
BASE_VIDEO = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_current.mp4"
BASE_SRT = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.srt"
ADDENDUM_VIDEO = OUT / "world_duel_source_qi_addendum.mp4"
ADDENDUM_AUDIO = OUT / "world_duel_source_qi_narration.mp3"
ADDENDUM_SRT = OUT / "world_duel_source_qi_subtitles.srt"
ADDENDUM_ASS = OUT / "world_duel_source_qi_captions.ass"
FULL_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-08_full_world_duel_qi.mp4"
FULL_SRT = OUT / "jianghu_next_stage_walkthrough_2026-10-08_full_world_duel_qi.srt"
MANIFEST = OUT / "evidence_manifest.json"
QA_DIR = OUT / "qa"
QA_DIR = OUT / "qa"
VOICE = "en-US-AriaNeural"
RATE = "-6%"
PAUSE_SECONDS = 0.8
FPS = 30

SEGMENTS = [
    {
        "image": "qi_tick_30_before.png",
        "caption": "B01 realtime sparring • detached exact-pair candidate",
        "text": (
            "This is the current detached B zero one Qinghe duel candidate, using Chen Yu "
            "and the authored rival with separate source loadouts. The open three by three "
            "board is a test fixture. The source portal cells and inner walls remain unspecified, "
            "so the world encounter stays closed."
        ),
    },
    {
        "image": "qi_tick_30_before.png",
        "caption": "Owner-selected cadence • 30 realtime ticks per source turn",
        "text": (
            "The owner selected thirty realtime ticks for each source legacy turn. That is a "
            "half second interval at sixty ticks per second in this candidate, not universal "
            "timing equivalence. The detached ruleset pins this cadence, while each actor "
            "retains its own source Qi regeneration amount."
        ),
    },
    {
        "image": "qi_tick_30_before.png",
        "caption": "Before the boundary • Chen Yu and rival remain at 10 Qi",
        "text": (
            "The real encounter supplies six Qi per turn for Chen Yu and five for the rival. "
            "This frame shows both actors at ten Qi just before the update. Reaching tick thirty "
            "does not apply it until the next reducer step, which makes the boundary visible."
        ),
    },
    {
        "image": "qi_tick_30_after.png",
        "caption": "Tick 30 • Chen Yu +6 Qi • Qinghe rival +5 Qi",
        "text": (
            "At tick thirty, the reducer regenerates six Qi for Chen Yu, moving ten to sixteen, "
            "and five for the rival, moving ten to fifteen. Both events are recorded before "
            "action work. The deck, hit, and effect random cursors are unchanged."
        ),
    },
    {
        "image": "qi_tick_30_after.png",
        "caption": "Continuous Godot capture • scripted detached gameplay",
        "text": (
            "The normal speed Godot capture runs for one hundred twenty seconds and records "
            "one thousand seven hundred ninety eight frames. Across separate source-build "
            "traces it includes drafts, movement, projectiles, attacks and seventy six Qi "
            "regeneration events. Commands are scripted; no world state or rewards are used."
        ),
    },
    {
        "image": "qi_tick_30_after.png",
        "caption": "Candidate evidence only • B01 world entry and B02 remain closed",
        "text": (
            "This is mapping and gameplay evidence, not human timing acceptance or balance. "
            "The open board does not infer portal endpoints or alley walls. No production "
            "battle, save, settlement, or reward path ran. World entry stays closed until the "
            "authoritative source geometry is supplied, and B zero two remains closed."
        ),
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


def combine_srt(base_text: str, addendum_text: str, offset: float) -> str:
    base_blocks = [block for block in base_text.strip().split("\n\n") if block.strip()]
    new_blocks = [block for block in addendum_text.strip().split("\n\n") if block.strip()]
    combined = list(base_blocks)
    for number, block in enumerate(new_blocks, start=len(base_blocks) + 1):
        lines = block.splitlines()
        start, end = lines[1].split(" --> ", maxsplit=1)
        lines[0] = str(number)
        lines[1] = f"{srt_time(parse_srt_time(start) + offset)} --> {srt_time(parse_srt_time(end) + offset)}"
        combined.append("\n".join(lines))
    return "\n\n".join(combined) + "\n"


def wrap_text(text: str, width: int = 74) -> str:
    lines: list[str] = []
    current = ""
    for word in text.split():
        if current and len(current) + len(word) + 1 > width:
            lines.append(current)
            current = word
        else:
            current = f"{current} {word}".strip()
    if current:
        lines.append(current)
    return "\n".join(lines)


def prepare_narration() -> tuple[list[dict[str, object]], float]:
    edge_tts = shutil.which("edge-tts")
    if not edge_tts:
        raise SystemExit("edge-tts is required to generate the current B01 narration.")
    narration_dir = OUT / "narration"
    narration_dir.mkdir(parents=True, exist_ok=True)
    prepared: list[dict[str, object]] = []
    elapsed = 0.0
    for index, segment in enumerate(SEGMENTS, start=1):
        audio = narration_dir / f"scene_{index:02d}.mp3"
        text_path = narration_dir / f"scene_{index:02d}.txt"
        text = str(segment["text"])
        if not audio.is_file() or not text_path.is_file() \
                or text_path.read_text(encoding="utf-8") != text:
            run([
                edge_tts, "--voice", VOICE, f"--rate={RATE}", "--text", text,
                "--write-media", str(audio),
            ])
            text_path.write_text(text, encoding="utf-8")
        speech_seconds = duration(audio)
        slide_seconds = speech_seconds + PAUSE_SECONDS
        prepared.append({
            "index": index,
            "image": str(segment["image"]),
            "caption": str(segment["caption"]),
            "transcript": text,
            "audio_file": str(audio.relative_to(ROOT)).replace("\\", "/"),
            "audio_duration_seconds": round(speech_seconds, 3),
            "start_seconds": round(elapsed, 3),
            "end_seconds": round(elapsed + speech_seconds, 3),
            "slide_duration_seconds": round(slide_seconds, 3),
        })
        elapsed += slide_seconds
    return prepared, elapsed


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    continuous = json.loads(CONTINUOUS_REPORT.read_text(encoding="utf-8"))
    if capture.get("errors") or continuous.get("errors") or not continuous.get("ok"):
        raise SystemExit("The current Godot capture reports an error.")
    if not BASE_VIDEO.is_file() or not BASE_SRT.is_file():
        raise SystemExit("The previously verified long B01 walkthrough inputs are missing.")
    frame_dir = Path(str(continuous["capture_frame_directory"]))
    frame_count = int(continuous["capture_frame_count"])
    if frame_count < 100 or not (frame_dir / "frame_000001.jpg").is_file():
        raise SystemExit("The continuous Godot gameplay frames are incomplete.")

    prepared, narration_timeline = prepare_narration()
    captured_video_seconds = frame_count / 15.0
    video_seconds = max(captured_video_seconds, narration_timeline + 0.5)
    post_capture_hold_seconds = video_seconds - captured_video_seconds
    srt_blocks: list[str] = []
    ass_events: list[str] = []
    for item in prepared:
        start = float(item["start_seconds"])
        end = float(item["end_seconds"]) + 0.3
        srt_blocks.append(
            f"{item['index']}\n{srt_time(start)} --> {srt_time(end)}\n"
            f"{wrap_text(str(item['transcript']))}"
        )
        ass_events.append(
            f"Dialogue: 0,{ass_time(start)},{ass_time(end)},Default,,0,0,0,,"
            f"{{\\an8\\pos(640,88)}}{item['caption']}"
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
        segment_duration = float(item["audio_duration_seconds"]) + PAUSE_SECONDS
        audio_filters.append(
            f"[{index}:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
            f"apad=pad_dur={PAUSE_SECONDS},atrim=duration={segment_duration:.3f},"
            f"asetpts=PTS-STARTPTS[a{index}]"
        )
    audio_labels = "".join(f"[a{index}]" for index in range(len(prepared)))
    audio_filters.append(f"{audio_labels}concat=n={len(prepared)}:v=0:a=1[narration]")
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *audio_inputs,
        "-filter_complex", ";".join(audio_filters), "-map", "[narration]",
        "-c:a", "libmp3lame", "-b:a", "160k", str(ADDENDUM_AUDIO),
    ])

    caption_path = ADDENDUM_ASS.relative_to(ROOT).as_posix()
    audio_pad = max(1.0, video_seconds - narration_timeline + 0.2)
    video_filter = (
        "fps=30,scale=1280:720:flags=lanczos,setsar=1,"
        f"tpad=stop_mode=clone:stop_duration={post_capture_hold_seconds:.3f},"
        f"subtitles=filename={caption_path}"
    )
    audio_filter = f"apad=pad_dur={audio_pad},atrim=duration={video_seconds:.3f},asetpts=PTS-STARTPTS"
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
        "-framerate", "15", "-start_number", "1", "-i",
        str(frame_dir / "frame_%06d.jpg"), "-i", str(ADDENDUM_AUDIO),
        "-vf", video_filter, "-af", audio_filter,
        "-t", f"{video_seconds:.3f}", "-r", str(FPS),
        "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-ar", "48000",
        "-movflags", "+faststart", str(ADDENDUM_VIDEO),
    ])

    with tempfile.TemporaryDirectory(prefix="jianghu_b01_world_duel_qi_") as temp_name:
        temp_dir = Path(temp_name)
        concat_file = temp_dir / "walkthrough.txt"
        concat_file.write_text(
            f"file '{BASE_VIDEO.as_posix()}'\nfile '{ADDENDUM_VIDEO.as_posix()}'\n",
            encoding="utf-8",
        )
        try:
            run([
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
                "-safe", "0", "-i", str(concat_file), "-c", "copy",
                "-movflags", "+faststart", str(FULL_VIDEO),
            ])
        except subprocess.CalledProcessError:
            run([
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(BASE_VIDEO),
                "-i", str(ADDENDUM_VIDEO), "-filter_complex",
                "[0:v]fps=30,scale=1280:720:flags=lanczos,setsar=1[v0];"
                "[1:v]fps=30,scale=1280:720:flags=lanczos,setsar=1[v1];"
                "[0:a]aresample=48000[a0];[1:a]aresample=48000[a1];"
                "[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]",
                "-map", "[v]", "-map", "[a]", "-c:v", "libx264", "-preset", "medium",
                "-crf", "19", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k",
                "-ar", "48000", "-movflags", "+faststart", str(FULL_VIDEO),
            ])

    base_seconds = duration(BASE_VIDEO)
    FULL_SRT.write_text(
        combine_srt(BASE_SRT.read_text(encoding="utf-8"),
                    ADDENDUM_SRT.read_text(encoding="utf-8"), base_seconds),
        encoding="utf-8",
    )

    QA_DIR.mkdir(exist_ok=True)
    addendum_seconds = duration(ADDENDUM_VIDEO)
    video_review_frames: list[dict[str, object]] = []
    for index, review_time in enumerate([2.0, 42.0, 82.0, max(0.0, addendum_seconds - 2.0)], start=1):
        frame = QA_DIR / f"addendum_review_{index}.jpg"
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

    source_paths = [
        CAPTURE_REPORT,
        CONTINUOUS_REPORT,
        ROOT / "godot/reports/next_stage/b01/b01_world_duel_source_qi_capture_20261008.gd",
        ROOT / "godot/reports/next_stage/b01/b01_world_duel_source_qi_continuous_capture_20261008.gd",
        ROOT / "godot/reports/next_stage/b01/b01_world_duel_source_qi_continuous_capture_20261008.tscn",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/rulesets.json",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/scenarios.json",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_battle_step.gd",
        ROOT / "godot/tests/unit/test_world_sparring_duel_playtest.gd",
        ROOT / "godot/tests/unit/test_world_sparring_mapper.gd",
    ]
    manifest = {
        "schema": "jianghu.b01.world_duel_source_qi_walkthrough.v1",
        "candidate_only": True,
        "capture_method": "Godot game-side ViewportTexture at normal engine time scale",
        "candidate_content_hash": capture.get("content_hash"),
        "engine": capture.get("engine", {}).get("string", ""),
        "narration_engine": "Microsoft Edge TTS via edge-tts",
        "voice": VOICE,
        "rate": RATE,
        "continuous_capture": continuous,
        "boundary_capture": capture,
        "narration_segments": prepared,
        "video_review_frames": video_review_frames,
        "addendum": {
            "video": str(ADDENDUM_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "video_sha256": sha256(ADDENDUM_VIDEO),
            "duration_seconds": round(duration(ADDENDUM_VIDEO), 3),
            "continuous_capture_duration_seconds": round(captured_video_seconds, 3),
            "post_capture_last_frame_hold_seconds": round(post_capture_hold_seconds, 3),
            "audio": str(ADDENDUM_AUDIO.relative_to(ROOT)).replace("\\", "/"),
            "audio_sha256": sha256(ADDENDUM_AUDIO),
            "subtitles": str(ADDENDUM_SRT.relative_to(ROOT)).replace("\\", "/"),
            "subtitles_sha256": sha256(ADDENDUM_SRT),
        },
        "full_walkthrough": {
            "base_video": str(BASE_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "base_duration_seconds": round(base_seconds, 3),
            "video": str(FULL_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "video_sha256": sha256(FULL_VIDEO),
            "duration_seconds": round(duration(FULL_VIDEO), 3),
            "subtitles": str(FULL_SRT.relative_to(ROOT)).replace("\\", "/"),
            "subtitles_sha256": sha256(FULL_SRT),
            "appended_addendum": str(ADDENDUM_VIDEO.relative_to(ROOT)).replace("\\", "/"),
        },
        "source_sha256": {
            str(path.relative_to(ROOT)).replace("\\", "/"): sha256(path)
            for path in source_paths
        },
        "limitations": [
            "Gameplay inputs are scripted; this is not ordinary human input or balance evidence.",
            "The continuous run uses separate detached scenario traces; it does not attach to canonical world state.",
            "The open 3x3 board does not assert source portal or interior wall geometry.",
            "No production battle entry, world save, settlement, or reward path ran.",
            "B01 world entry and B02 remain closed pending authoritative source geometry.",
        ],
    }
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    readme = """# B01 current-source Qi cadence walkthrough — 2026-10-08

The [two-minute Godot gameplay addendum](world_duel_source_qi_addendum.mp4) includes Edge TTS narration, burned-in captions, and an [SRT sidecar](world_duel_source_qi_subtitles.srt). The updated [full B01 walkthrough](jianghu_next_stage_walkthrough_2026-10-08_full_world_duel_qi.mp4) preserves the existing 15-minute walkthrough and appends this current-source duel segment. The [combined subtitles](jianghu_next_stage_walkthrough_2026-10-08_full_world_duel_qi.srt) include both parts.

The 120-second gameplay capture advances the detached B01 candidate through the running Godot presentation at a nominal 15 viewport frames per second and 60 reducer ticks per second. The final captured frame is held briefly so the full narration and captions finish. The accompanying [boundary screenshots](../../../../godot/reports/next_stage/b01/world_duel_source_qi_20261008/) and [capture report](../../../../godot/reports/next_stage/b01/world_duel_source_qi_20261008/capture_report.json) show the tick-30 mapping: Chen Yu regenerates 6 Qi and the rival 5, with unchanged RNG cursors.

All media is candidate evidence. Commands are scripted, values are not balance acceptance, and the 3x3 fixture does not supply authoritative alley geometry. B01 world entry and B02 remain closed. The [evidence manifest](evidence_manifest.json) pins the media, source files, capture reports, engine, and limitations.
"""
    (OUT / "README.md").write_text(readme, encoding="utf-8")
    print(json.dumps(manifest, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
