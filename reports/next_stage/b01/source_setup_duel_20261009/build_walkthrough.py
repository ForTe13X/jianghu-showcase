from __future__ import annotations

import hashlib
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
CAPTURE_REPORT = ROOT / "godot/reports/next_stage/b01/source_setup_duel_20261009/capture_report.json"
BASE_DIR = ROOT / "reports/next_stage/b01/baseline_jingang_auto_duel_20261008"
BASE_VIDEO = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_with_leiyin_and_baseline_duels.mp4"
BASE_SRT = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_with_leiyin_and_baseline_duels.srt"
CHAPTER_VIDEO = OUT / "source_setup_duel_narrated_chapter.mp4"
CHAPTER_AUDIO = OUT / "source_setup_duel_edge_tts_audio.mp3"
CHAPTER_SRT = OUT / "source_setup_duel_subtitles.srt"
CHAPTER_ASS = OUT / "source_setup_duel_burned_subtitles.ass"
FULL_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-09_full_dynamic_source_setup.mp4"
FULL_SRT = OUT / "jianghu_next_stage_walkthrough_2026-10-09_full_dynamic_source_setup.srt"
MANIFEST = OUT / "evidence_manifest.json"
QA_DIR = OUT / "qa"
VOICE = "en-US-AriaNeural"
RATE = "-6%"
FPS = 30
PAUSE_SECONDS = 0.8

SEGMENTS = [
    {
        "kind": "still",
        "image": "opening_draft.png",
        "caption": "Dynamic source setup • opening draft • detached B01 candidate",
        "text": (
            "This chapter starts from an ephemeral, source-backed Qinghe rival setup; no user save is loaded. "
            "Chen Yu's selected starting health is eighty-three of one hundred twenty, with the control "
            "loadout and Beiming Pei. Applying the accessory once gives attack six and speed eleven. The "
            "source deck has two candidate cards per skill. Its setup hash is separate from the fixed "
            "experiment content hash. This route remains detached from world entry."
        ),
    },
    {
        "kind": "still",
        "image": "first_hit.png",
        "caption": "First hit • RT tick 58 • candidate timing under automatic policy",
        "text": (
            "The opening draft offers five cards from the source-matched candidate deck. The scripted "
            "policy commits three, then both actors use their candidate automatic policy. Chen Yu's first "
            "hit lands at real-time tick fifty-eight. This shows the current action timing under one seed; "
            "it does not establish human control feel or balance."
        ),
    },
    {
        "kind": "gameplay",
        "caption": "Continuous Godot viewport capture • one frame per reducer tick",
        "text": (
            "This continuous segment follows the reducer trace from the opening actions through the "
            "terminal result. Godot's live game viewport supplied each frame at thirty frames per second. "
            "The candidate uses the experiment's open three by three board and selected action profiles. "
            "That board is a test stand-in because the source portal endpoints and inner alley walls have "
            "not been mapped."
        ),
    },
    {
        "kind": "still",
        "image": "first_qi_regen.png",
        "caption": "Source-turn Qi • tick 30 • 30 RT ticks per legacy turn",
        "text": (
            "At real-time tick thirty, the selected source-turn cadence regenerates six Qi for Chen Yu "
            "and five for the rival, subject to their Qi caps. The full trace records thirty-one Qi "
            "regeneration events. The same owner-selected thirty tick boundary governs Jin'gang's detached "
            "control-toughness decay candidate. Jin'gang is not in this rival duel, so that decay is covered "
            "by the separate source-statline test rather than this footage."
        ),
    },
    {
        "kind": "still",
        "image": "terminal.png",
        "caption": "Terminal result • Chen Yu defeat • source geometry gate remains held",
        "text": (
            "The fixed-seed candidate ends in Chen Yu's defeat at tick twelve sixty-five, with zero hit "
            "points against the rival's thirty-eight of one hundred thirty-five. The recorded final "
            "state hash is listed in the report, and the source world and encounter setup remain "
            "unchanged. This is one scripted "
            "candidate result. World entry, saving, settlement and rewards stay closed until authoritative "
            "portal endpoints and inner-wall geometry are supplied."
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


def shifted_srt(base: str, addendum: str, offset: float) -> str:
    base_blocks = [block for block in re.split(r"\n\s*\n", base.strip()) if block]
    new_blocks = [block for block in re.split(r"\n\s*\n", addendum.strip()) if block]
    combined = list(base_blocks)
    for number, block in enumerate(new_blocks, start=len(base_blocks) + 1):
        lines = block.splitlines()
        start, end = lines[1].split(" --> ", maxsplit=1)
        lines[0] = str(number)
        lines[1] = f"{srt_time(parse_srt_time(start) + offset)} --> {srt_time(parse_srt_time(end) + offset)}"
        combined.append("\n".join(lines))
    return "\n\n".join(combined) + "\n"


def sentence_cues(text: str, start: float, speech_seconds: float, first_number: int) -> tuple[list[str], int]:
    sentences = [value.strip() for value in re.split(r"(?<=[.!?])\s+", text.strip()) if value.strip()]
    weights = [max(1, len(sentence.split())) for sentence in sentences]
    total_words = sum(weights)
    elapsed_words = 0
    blocks: list[str] = []
    for index, (sentence, weight) in enumerate(zip(sentences, weights), start=first_number):
        cue_start = start + speech_seconds * elapsed_words / total_words
        elapsed_words += weight
        cue_end = start + speech_seconds * elapsed_words / total_words + 0.45
        blocks.append(f"{index}\n{srt_time(cue_start)} --> {srt_time(cue_end)}\n{sentence}")
    return blocks, first_number + len(sentences)


def build_clip(kind: str, source: Path, audio: Path, output: Path,
        clip_duration: float, gameplay_duration: float) -> None:
    if kind == "gameplay":
        inputs = ["-framerate", str(FPS), "-start_number", "0", "-i",
            str(source / "frame_%05d.jpg"), "-i", str(audio)]
        video_filter = (
            f"scale=1280:720:flags=neighbor,setsar=1,format=yuv420p,tpad="
            f"stop_mode=clone:stop_duration={max(0.0, clip_duration - gameplay_duration):.3f}"
        )
    else:
        inputs = ["-loop", "1", "-framerate", str(FPS), "-i", str(source), "-i", str(audio)]
        video_filter = "scale=1280:720:flags=neighbor,setsar=1,format=yuv420p"
    audio_filter = (
        "aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
        f"apad=pad_dur={clip_duration:.3f},atrim=duration={clip_duration:.3f},asetpts=PTS-STARTPTS"
    )
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *inputs,
        "-vf", video_filter, "-af", audio_filter, "-t", f"{clip_duration:.3f}",
        "-r", str(FPS), "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-ar", "48000",
        "-movflags", "+faststart", str(output),
    ])


def concat_videos(first: Path, second: Path, output: Path, temp_dir: Path) -> None:
    concat_file = temp_dir / f"{output.stem}_concat.txt"
    concat_file.write_text(
        f"file '{first.as_posix()}'\nfile '{second.as_posix()}'\n", encoding="utf-8"
    )
    try:
        run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
            "-safe", "0", "-i", str(concat_file), "-c", "copy", "-movflags", "+faststart",
            str(output)])
    except subprocess.CalledProcessError:
        graph = (
            "[0:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v0];"
            "[1:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v1];"
            "[0:a]aresample=48000[a0];[1:a]aresample=48000[a1];"
            "[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]"
        )
        run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(first),
            "-i", str(second), "-filter_complex", graph, "-map", "[v]", "-map", "[a]",
            "-c:v", "libx264", "-preset", "medium", "-crf", "19", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "160k", "-ar", "48000", "-movflags", "+faststart",
            str(output)])


def main() -> None:
    if not shutil.which("ffmpeg") or not shutil.which("ffprobe") or not shutil.which("edge-tts"):
        raise SystemExit("ffmpeg, ffprobe and edge-tts must be available on PATH.")
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    if not capture.get("success") or capture.get("errors"):
        raise SystemExit("The Godot source setup capture report is not successful.")
    if not capture.get("candidate_only") or capture.get("world_entry_allowed"):
        raise SystemExit("The source setup recording is not marked as detached candidate evidence.")
    if capture["source_turn_policy"].get("ticks_per_legacy_turn") != 30:
        raise SystemExit("The source setup recording does not pin the selected 30-tick cadence.")
    for relative_path, expected_hash in capture.get("source_hashes", {}).items():
        source = ROOT / "godot" / relative_path
        if not source.is_file() or sha256(source) != expected_hash:
            raise SystemExit(f"Source hash drifted after the Godot capture: {source}")
    if not BASE_VIDEO.is_file() or not BASE_SRT.is_file():
        raise SystemExit("The existing long B01 walkthrough and its subtitle file are required.")
    frame_dir = Path(capture["viewport_recording"]["raw_frame_directory"])
    frame_count = int(capture["viewport_recording"]["frame_count"])
    gameplay_seconds = frame_count / FPS
    if frame_count < 100 or not (frame_dir / "frame_00000.jpg").is_file() \
            or not (frame_dir / f"frame_{frame_count - 1:05d}.jpg").is_file():
        raise SystemExit("The complete in-game viewport frame sequence is unavailable.")

    narration_dir = OUT / "narration"
    narration_dir.mkdir(parents=True, exist_ok=True)
    prepared: list[dict[str, object]] = []
    cursor = 0.0
    next_subtitle = 1
    for index, segment in enumerate(SEGMENTS, start=1):
        audio = narration_dir / f"segment_{index:02d}.mp3"
        text_path = narration_dir / f"segment_{index:02d}.txt"
        transcript = str(segment["text"])
        if not audio.is_file() or not text_path.is_file() \
                or text_path.read_text(encoding="utf-8") != transcript:
            run(["edge-tts", "--voice", VOICE, f"--rate={RATE}", "--text", transcript,
                "--write-media", str(audio)])
            text_path.write_text(transcript, encoding="utf-8")
        speech_seconds = duration(audio)
        footage_seconds = gameplay_seconds if segment["kind"] == "gameplay" else 0.0
        clip_seconds = max(speech_seconds + PAUSE_SECONDS, footage_seconds)
        subtitle_blocks, next_subtitle = sentence_cues(
            transcript, cursor, speech_seconds, next_subtitle
        )
        prepared.append({
            **segment,
            "index": index,
            "audio": audio,
            "transcript": transcript,
            "speech_seconds": speech_seconds,
            "clip_seconds": clip_seconds,
            "start_seconds": cursor,
            "end_seconds": cursor + clip_seconds,
            "subtitle_blocks": subtitle_blocks,
        })
        cursor += clip_seconds

    CHAPTER_SRT.write_text(
        "\n\n".join(block for segment in prepared for block in segment["subtitle_blocks"]) + "\n",
        encoding="utf-8",
    )
    ass_header = """[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 720
ScaledBorderAndShadow: yes
WrapStyle: 2

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Arial,18,&H00FFFFFF,&H000000FF,&H00000000,&H99000000,1,0,1,2,1,8,64,64,8,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    ass_events = []
    for segment in prepared:
        for block in segment["subtitle_blocks"]:
            lines = str(block).splitlines()
            cue_start, cue_end = lines[1].split(" --> ", maxsplit=1)
            subtitle = " ".join(lines[2:]).replace("{", "(").replace("}", ")")
            ass_events.append(
                f"Dialogue: 0,{ass_time(parse_srt_time(cue_start))},"
                f"{ass_time(parse_srt_time(cue_end))},Default,,0,0,0,,"
                f"{{\\an8\\pos(640,82)}}{subtitle}"
            )
    CHAPTER_ASS.write_text(ass_header + "\n".join(ass_events) + "\n", encoding="utf-8")

    with tempfile.TemporaryDirectory(prefix="jianghu_b01_dynamic_setup_") as temp_name:
        temp_dir = Path(temp_name)
        clips: list[Path] = []
        for segment in prepared:
            clip = temp_dir / f"segment_{int(segment['index']):02d}.mp4"
            source = frame_dir if segment["kind"] == "gameplay" else OUT / str(segment["image"])
            if segment["kind"] != "gameplay" and not source.is_file():
                source = ROOT / "godot" / "reports/next_stage/b01/source_setup_duel_20261009" / str(segment["image"])
            build_clip(str(segment["kind"]), source, Path(segment["audio"]), clip,
                float(segment["clip_seconds"]), gameplay_seconds)
            clips.append(clip)
        chapter_concat = temp_dir / "chapter.ffconcat"
        chapter_concat.write_text("ffconcat version 1.0\n" + "".join(
            f"file '{clip.as_posix()}'\n" for clip in clips
        ), encoding="utf-8")
        raw_chapter = temp_dir / "raw_chapter.mp4"
        run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
            "-safe", "0", "-i", str(chapter_concat), "-c", "copy", "-movflags", "+faststart",
            str(raw_chapter)])
        ass_relative = CHAPTER_ASS.relative_to(ROOT).as_posix()
        run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(raw_chapter),
            "-vf", f"subtitles=filename={ass_relative}", "-c:v", "libx264", "-preset", "medium",
            "-crf", "19", "-pix_fmt", "yuv420p", "-c:a", "copy", "-movflags", "+faststart",
            str(CHAPTER_VIDEO)])
        run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(CHAPTER_VIDEO),
            "-vn", "-c:a", "libmp3lame", "-b:a", "160k", str(CHAPTER_AUDIO)])
        base_duration = duration(BASE_VIDEO)
        concat_videos(BASE_VIDEO, CHAPTER_VIDEO, FULL_VIDEO, temp_dir)

    FULL_SRT.write_text(shifted_srt(BASE_SRT.read_text(encoding="utf-8"),
        CHAPTER_SRT.read_text(encoding="utf-8"), base_duration), encoding="utf-8")
    QA_DIR.mkdir(exist_ok=True)
    chapter_duration = duration(CHAPTER_VIDEO)
    qa_times = [1.0, float(prepared[1]["start_seconds"]) + 2.0,
        float(prepared[3]["start_seconds"]) + 2.0, max(0.0, chapter_duration - 2.0)]
    qa_frames = []
    for index, seconds in enumerate(qa_times, start=1):
        frame = QA_DIR / f"chapter_review_{index}.jpg"
        run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-ss", f"{seconds:.3f}",
            "-i", str(CHAPTER_VIDEO), "-frames:v", "1", "-q:v", "2", str(frame)])
        qa_frames.append({"path": str(frame.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(frame), "playback_seconds": round(seconds, 3)})

    source_paths = [
        OUT / "build_walkthrough.py",
        CAPTURE_REPORT,
        ROOT / "godot/reports/next_stage/b01/source_setup_duel_20261009/source_setup_duel_capture.gd",
        ROOT / "godot/reports/next_stage/b01/source_setup_duel_20261009/source_setup_duel_capture.tscn",
        ROOT / "godot/game/battle/world_sparring_candidate_factory.gd",
        ROOT / "godot/game/battle/world_sparring_mapper.gd",
        ROOT / "godot/labs/combat_rt_lab/presentation/battle_session.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_battle_factory.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_battle_step.gd",
        ROOT / "godot/tests/unit/test_rt_b01_jingang_source_statline.gd",
        ROOT / "godot/tests/unit/test_world_sparring_mapper.gd",
        BASE_VIDEO,
        BASE_SRT,
    ]
    manifest = {
        "schema": "jianghu.b01.dynamic_source_setup_walkthrough.v1",
        "candidate_only": True,
        "capture_method": capture["capture_method"],
        "narration_engine": "Microsoft Edge TTS via edge-tts",
        "voice": VOICE,
        "rate": RATE,
        "cadence_policy": {"rt_ticks_per_legacy_turn": 30,
            "player_qi_per_turn": capture["source_turn_policy"]["player_qi_regen_per_turn"],
            "rival_qi_per_turn": capture["source_turn_policy"]["rival_qi_regen_per_turn"],
            "jingang_control_toughness_decay_candidate_ticks": 30,
            "jingang_decay_exercised_in_current_duel": False},
        "gameplay_capture": capture["viewport_recording"],
        "result": capture["result"],
        "narration_segments": [{key: value for key, value in segment.items()
            if key not in {"audio", "subtitle_blocks"}} for segment in prepared],
        "qa_frames": qa_frames,
        "chapter": {"video": str(CHAPTER_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "video_sha256": sha256(CHAPTER_VIDEO), "duration_seconds": round(chapter_duration, 3),
            "audio": str(CHAPTER_AUDIO.relative_to(ROOT)).replace("\\", "/"),
            "audio_sha256": sha256(CHAPTER_AUDIO), "subtitles": str(CHAPTER_SRT.relative_to(ROOT)).replace("\\", "/"),
            "subtitles_sha256": sha256(CHAPTER_SRT), "burned_subtitles": str(CHAPTER_ASS.relative_to(ROOT)).replace("\\", "/"),
            "burned_subtitles_sha256": sha256(CHAPTER_ASS)},
        "full_walkthrough": {"video": str(FULL_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "video_sha256": sha256(FULL_VIDEO), "duration_seconds": round(duration(FULL_VIDEO), 3),
            "subtitles": str(FULL_SRT.relative_to(ROOT)).replace("\\", "/"),
            "subtitles_sha256": sha256(FULL_SRT), "appended_after_seconds": round(base_duration, 3)},
        "source_sha256": {str(path.relative_to(ROOT)).replace("\\", "/"): sha256(path)
            for path in source_paths},
        "limitations": capture["limits"],
    }
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"chapter_seconds": manifest["chapter"]["duration_seconds"],
        "full_walkthrough_seconds": manifest["full_walkthrough"]["duration_seconds"],
        "full_video": manifest["full_walkthrough"]["video"],
        "subtitles": manifest["full_walkthrough"]["subtitles"],
        "qa_frames": qa_frames}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
