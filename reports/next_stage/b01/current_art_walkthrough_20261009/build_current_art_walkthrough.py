from __future__ import annotations

import hashlib
import json
import shutil
import subprocess
from pathlib import Path


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
CAPTURE_DIR = ROOT / "godot/reports/next_stage/b01/baseline_full_duel_current_art_20261009"
CAPTURE_REPORT = CAPTURE_DIR / "capture_report.json"
BASE_DIR = ROOT / "reports/next_stage/b01/leiyin_jingang_auto_duel_20261008"
BASE_VIDEO = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_with_leiyin_auto_duel.mp4"
BASE_SRT = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_with_leiyin_auto_duel.srt"
RAW_VIDEO = OUT / "current_art_jingang_duel_viewport_capture.mp4"
CHAPTER_VIDEO = OUT / "current_art_jingang_duel_narrated_chapter.mp4"
CHAPTER_AUDIO = OUT / "current_art_jingang_duel_edge_tts_audio.mp3"
CHAPTER_SRT = OUT / "current_art_jingang_duel_subtitles.srt"
CHAPTER_ASS = OUT / "current_art_jingang_duel_burned_captions.ass"
FULL_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-09_full_with_jingang_current_art.mp4"
FULL_SRT = OUT / "jianghu_next_stage_walkthrough_2026-10-09_full_with_jingang_current_art.srt"
MANIFEST = OUT / "evidence_manifest.json"
QA_DIR = OUT / "qa"
NARRATION_DIR = OUT / "narration"
VOICE = "en-US-AriaNeural"
RATE = "-8%"
PAUSE_SECONDS = 0.55
FPS = 30

SEGMENTS: list[dict[str, str]] = [
    {
        "caption": "Qinghe sprite presentation • detached seed 71904",
        "text": (
            "This fixed seed detached duel renders Chen Yu and Jin'gang with their current Qinghe "
            "sprite sets on an open three by three candidate board. Every frame is captured from "
            "the Godot game viewport. Source portal endpoints and inner walls remain unverified, "
            "so B zero one world entry stays closed."
        ),
    },
    {
        "caption": "Four source skills • two candidate cards each • three drafted",
        "text": (
            "The candidate deck maps Chen Yu's four source slots to two cards each: Hengsao, "
            "Hantan, Liuye, and Pofeng. Three cards are selected for the automatic-policy trace; "
            "Jin'gang remains the NPC. These card counts and action profiles are tuning choices."
        ),
    },
    {
        "caption": "One viewport frame per RT tick • 30 frames per second",
        "text": (
            "The captured trace spans two thousand four hundred thirty seven realtime ticks, "
            "with one game-view frame per tick. It records one hundred fifteen actions, "
            "one hundred thirteen hits, twenty seven misses, and seventeen Qi regeneration "
            "events. The repeated reducer test produces the same final state hash."
        ),
    },
    {
        "caption": "30 RT ticks per source turn • Qi and toughness candidates",
        "text": (
            "This detached candidate uses thirty realtime ticks per source turn. Chen Yu "
            "regenerates six Qi and Jin'gang four at those boundaries. The source toughness meter "
            "candidate decays by fifteen at the same cadence. This four-skill baseline has no "
            "Leiyin control attempt, so it does not exercise toughness accumulation or resistance."
        ),
    },
    {
        "caption": "Defeat at tick 2,437 • candidate result, not a balance verdict",
        "text": (
            "At tick two thousand four hundred thirty seven, Chen Yu is defeated at zero HP, "
            "while Jin'gang has one hundred ninety three of two hundred eighty HP. Chen Yu "
            "deals eighty seven damage and Jin'gang one hundred thirty three. This is one "
            "automatic-policy result, not a human playtest or balance verdict. No world battle, "
            "save, settlement, or reward path ran. B zero one and B zero two stay closed until "
            "source arena geometry is authored and reviewed."
        ),
    },
]


def run(args: list[str], *, capture: bool = True) -> str:
    result = subprocess.run(args, cwd=ROOT, check=True, capture_output=capture, text=True)
    return result.stdout.strip() if capture else ""


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def ffprobe(path: Path) -> dict:
    return json.loads(run([
        "ffprobe", "-v", "error", "-show_entries",
        "format=duration:stream=codec_name,codec_type,width,height,r_frame_rate,sample_rate,channels,pix_fmt",
        "-of", "json", str(path),
    ]))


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


def wrap_words(text: str, width: int = 76) -> list[str]:
    lines: list[str] = []
    line = ""
    for word in text.split():
        if line and len(line) + len(word) + 1 > width:
            lines.append(line)
            line = word
        else:
            line = f"{line} {word}".strip()
    if line:
        lines.append(line)
    return lines


def prepare_narration() -> tuple[list[dict], float]:
    edge_tts = shutil.which("edge-tts")
    if not edge_tts:
        raise SystemExit("edge-tts is required for the requested narrated walkthrough.")
    NARRATION_DIR.mkdir(parents=True, exist_ok=True)
    prepared: list[dict] = []
    elapsed = 0.0
    for index, segment in enumerate(SEGMENTS, start=1):
        audio = NARRATION_DIR / f"scene_{index:02d}.mp3"
        transcript = NARRATION_DIR / f"scene_{index:02d}.txt"
        text = segment["text"]
        if not audio.is_file() or not transcript.is_file() or transcript.read_text(encoding="utf-8") != text:
            run([
                edge_tts, "--voice", VOICE, f"--rate={RATE}", "--text", text,
                "--write-media", str(audio),
            ])
            transcript.write_text(text, encoding="utf-8")
        speech = duration(audio)
        item = {
            **segment,
            "index": index,
            "audio": audio,
            "audio_duration_seconds": speech,
            "start_seconds": elapsed,
            "speech_end_seconds": elapsed + speech,
            "end_seconds": elapsed + speech + PAUSE_SECONDS,
        }
        prepared.append(item)
        elapsed += speech + PAUSE_SECONDS
    return prepared, elapsed


def write_subtitles(prepared: list[dict]) -> None:
    srt_blocks: list[str] = []
    ass_events: list[str] = []
    for item in prepared:
        start = float(item["start_seconds"])
        end = float(item["speech_end_seconds"]) + 0.25
        text = str(item["text"])
        srt_blocks.append(
            f"{item['index']}\n{srt_time(start)} --> {srt_time(end)}\n"
            + "\n".join(wrap_words(text))
        )
        caption = r"\N".join(wrap_words(str(item["caption"]), width=32))
        caption = caption.replace("{", "\\{").replace("}", "\\}")
        ass_events.append(
            f"Dialogue: 0,{ass_time(start)},{ass_time(end)},Default,,0,0,0,,"
            f"{{\\an5\\pos(195,565)\\fs18}}{caption}"
        )
    CHAPTER_SRT.write_text("\n\n".join(srt_blocks) + "\n", encoding="utf-8")
    header = """[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 720
ScaledBorderAndShadow: yes
WrapStyle: 2

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Arial,22,&H00FFFFFF,&H000000FF,&H00000000,&HCC000000,1,0,3,1,0,2,64,64,20,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    CHAPTER_ASS.write_text(header + "\n".join(ass_events) + "\n", encoding="utf-8")


def build_narration_audio(prepared: list[dict], timeline: float) -> None:
    inputs: list[str] = []
    filters: list[str] = []
    labels: list[str] = []
    for index, item in enumerate(prepared):
        inputs.extend(["-i", str(item["audio"])])
        clip_duration = float(item["end_seconds"]) - float(item["start_seconds"])
        filters.append(
            f"[{index}:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
            f"apad=pad_dur={PAUSE_SECONDS},atrim=duration={clip_duration:.3f},"
            f"asetpts=PTS-STARTPTS[a{index}]"
        )
        labels.append(f"[a{index}]")
    filters.append(f"{' '.join(labels)}concat=n={len(prepared)}:v=0:a=1[narration]")
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *inputs,
        "-filter_complex", ";".join(filters), "-map", "[narration]",
        "-c:a", "libmp3lame", "-b:a", "160k", str(CHAPTER_AUDIO),
    ])
    if abs(duration(CHAPTER_AUDIO) - timeline) > 0.6:
        raise SystemExit("The Edge TTS narration audio does not match the generated timeline.")


def build_raw_viewport_video(capture: dict) -> float:
    frame_info = capture["viewport_recording"]
    frame_dir = Path(frame_info["raw_frame_directory"])
    frame_count = int(frame_info["frame_count"])
    expected = int(capture["result"]["tick"]) + 3
    if frame_count < expected:
        raise SystemExit(f"The viewport capture has {frame_count} frames; expected at least {expected}.")
    first = frame_dir / "frame_00000.jpg"
    last = frame_dir / f"frame_{frame_count - 1:05d}.jpg"
    if not first.is_file() or not last.is_file():
        raise SystemExit("The continuous per-tick Godot viewport frame sequence is incomplete.")
    pattern = frame_dir / str(frame_info["frame_pattern"])
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
        "-framerate", str(FPS), "-start_number", "0", "-i", str(pattern),
        "-frames:v", str(frame_count), "-c:v", "libx264", "-preset", "medium",
        "-crf", "18", "-pix_fmt", "yuv420p", "-r", str(FPS), "-an",
        "-movflags", "+faststart", str(RAW_VIDEO),
    ])
    return frame_count / FPS


def build_chapter(prepared: list[dict], narration_timeline: float, gameplay_duration: float) -> float:
    total_duration = max(narration_timeline, gameplay_duration)
    freeze_duration = max(0.0, total_duration - gameplay_duration)
    subtitle_path = CHAPTER_ASS.relative_to(ROOT).as_posix()
    video_filter = (
        f"tpad=stop_mode=clone:stop_duration={freeze_duration:.3f},fps={FPS},setsar=1,"
        f"subtitles=filename={subtitle_path}:charenc=UTF-8"
    )
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(RAW_VIDEO),
        "-i", str(CHAPTER_AUDIO), "-vf", video_filter,
        "-map", "0:v:0", "-map", "1:a:0", "-t", f"{total_duration:.3f}",
        "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuvj420p", "-color_range", "pc",
        "-c:a", "aac", "-b:a", "160k", "-ar", "48000",
        "-movflags", "+faststart", str(CHAPTER_VIDEO),
    ])
    if abs(duration(CHAPTER_VIDEO) - total_duration) > 0.6:
        raise SystemExit("The narrated chapter duration does not match its audio timeline.")
    return total_duration


def combine_srt(base_text: str, addendum_text: str, offset: float) -> str:
    import re

    def parse_time(value: str) -> float:
        hours, minutes, seconds = value.split(":")
        whole, millis = seconds.split(",")
        return int(hours) * 3600 + int(minutes) * 60 + int(whole) + int(millis) / 1000

    blocks = [block.strip() for block in re.split(r"\n\s*\n", base_text.strip()) if block.strip()]
    appended = [block.strip() for block in re.split(r"\n\s*\n", addendum_text.strip()) if block.strip()]
    for number, block in enumerate(appended, start=len(blocks) + 1):
        lines = block.splitlines()
        start, end = lines[1].split(" --> ", 1)
        lines[0] = str(number)
        lines[1] = f"{srt_time(parse_time(start) + offset)} --> {srt_time(parse_time(end) + offset)}"
        blocks.append("\n".join(lines))
    return "\n\n".join(blocks) + "\n"


def append_walkthrough(base_duration: float) -> None:
    if not BASE_VIDEO.is_file() or not BASE_SRT.is_file():
        raise SystemExit("The existing narrated B01 walkthrough and subtitles are required.")
    concat_file = OUT / "walkthrough_concat.txt"
    concat_file.write_text(
        f"file '{BASE_VIDEO.as_posix()}'\nfile '{CHAPTER_VIDEO.as_posix()}'\n",
        encoding="utf-8",
    )
    result = subprocess.run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
        "-safe", "0", "-i", str(concat_file), "-c", "copy", "-movflags", "+faststart",
        str(FULL_VIDEO),
    ], cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        filters = (
            "[0:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v0];"
            "[1:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v1];"
            "[0:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo[a0];"
            "[1:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo[a1];"
            "[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]"
        )
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(BASE_VIDEO),
            "-i", str(CHAPTER_VIDEO), "-filter_complex", filters,
            "-map", "[v]", "-map", "[a]", "-c:v", "libx264", "-preset", "medium",
            "-crf", "19", "-pix_fmt", "yuvj420p", "-color_range", "pc",
            "-c:a", "aac", "-b:a", "160k", "-ar", "48000", "-movflags", "+faststart",
            str(FULL_VIDEO),
        ])
    FULL_SRT.write_text(
        combine_srt(BASE_SRT.read_text(encoding="utf-8"), CHAPTER_SRT.read_text(encoding="utf-8"), base_duration),
        encoding="utf-8",
    )
    concat_file.unlink(missing_ok=True)


def capture_qa_frames(prepared: list[dict], gameplay_duration: float, total_duration: float) -> None:
    QA_DIR.mkdir(parents=True, exist_ok=True)
    times = sorted({
        1.0,
        24 / FPS + 0.1,
        gameplay_duration * 0.5,
        min(gameplay_duration - 0.1, 1200 / FPS + 0.1),
        min(total_duration - 0.1, gameplay_duration + 0.5),
    })
    for index, when in enumerate(times, start=1):
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-ss", f"{when:.3f}",
            "-i", str(CHAPTER_VIDEO), "-frames:v", "1", "-q:v", "2",
            str(QA_DIR / f"chapter_frame_{index}.jpg"),
        ])


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    result = capture.get("result", {})
    if not capture.get("success") or result.get("terminal") != "defeat" or int(result.get("tick", -1)) != 2437:
        raise SystemExit("The Godot capture report does not contain the successful expected fixed-seed duel.")
    if result.get("final_state_hash") != "9fb47824cfddbddaee6988eb3985cc8c6f659783b4f2c235cbb255f842b0110c":
        raise SystemExit("The captured final state hash does not match the reducer playtest.")
    prepared, narration_timeline = prepare_narration()
    write_subtitles(prepared)
    build_narration_audio(prepared, narration_timeline)
    gameplay_duration = build_raw_viewport_video(capture)
    total_duration = build_chapter(prepared, narration_timeline, gameplay_duration)
    base_duration = duration(BASE_VIDEO)
    append_walkthrough(base_duration)
    capture_qa_frames(prepared, gameplay_duration, total_duration)

    source_paths = [
        CAPTURE_REPORT,
        ROOT / "godot/reports/next_stage/b01/b01_jingang_baseline_current_art_capture_20261009.gd",
        ROOT / "godot/reports/next_stage/b01/b01_jingang_baseline_current_art_capture_20261009.tscn",
        ROOT / "godot/tests/unit/test_rt_b01_jingang_baseline_detached_duel.gd",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1/rulesets.json",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1/skills.json",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1/decks.json",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1/scenarios.json",
        ROOT / "godot/labs/combat_rt_lab/presentation/battle_session.gd",
        ROOT / "godot/labs/combat_rt_lab/presentation/board_canvas.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_battle_factory.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_battle_step.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/action_rules.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/hit_rules.gd",
        ROOT / "godot/labs/skeleton_lab/assets/sprites/chen_yu.png",
        ROOT / "godot/labs/skeleton_lab/assets/sprites/chen_yu_attack.png",
        ROOT / "godot/labs/skeleton_lab/assets/sprites/chen_yu_hit.png",
        ROOT / "godot/labs/skeleton_lab/assets/sprites/chen_yu_down.png",
        ROOT / "godot/labs/skeleton_lab/assets/sprites/jingang_zunzhe.png",
        ROOT / "godot/labs/skeleton_lab/assets/sprites/jingang_zunzhe_attack.png",
        ROOT / "godot/labs/skeleton_lab/assets/sprites/jingang_zunzhe_hit.png",
        ROOT / "godot/labs/skeleton_lab/assets/sprites/jingang_zunzhe_down.png",
        Path(__file__).resolve(),
        BASE_VIDEO,
        BASE_SRT,
    ]
    outputs = [RAW_VIDEO, CHAPTER_VIDEO, CHAPTER_AUDIO, CHAPTER_SRT, CHAPTER_ASS, FULL_VIDEO, FULL_SRT]
    chapter_probe = ffprobe(CHAPTER_VIDEO)
    full_probe = ffprobe(FULL_VIDEO)
    if abs(float(full_probe["format"]["duration"]) - (base_duration + total_duration)) > 0.8:
        raise SystemExit("The refreshed full walkthrough duration does not include the complete new chapter.")
    manifest = {
        "schema": "jianghu.b01.baseline_jingang_current_art_walkthrough.v1",
        "generated_date": "2026-10-09",
        "narration": {"service": "Edge TTS", "voice": VOICE, "rate": RATE,
            "segments": [{"index": item["index"], "caption": item["caption"],
                "text": item["text"], "start_seconds": round(item["start_seconds"], 3),
                "speech_end_seconds": round(item["speech_end_seconds"], 3)} for item in prepared]},
        "capture": {"mode": capture["execution_mode"], "report_sha256": sha256(CAPTURE_REPORT),
            "frame_count": int(capture["viewport_recording"]["frame_count"]),
            "frame_rate": int(capture["viewport_recording"]["frame_rate"]),
            "one_viewport_frame_per_rt_tick": True,
            "gameplay_duration_seconds": round(gameplay_duration, 3),
            "sample_keyframes": [{"name": item["name"], "tick": item["tick"], "sha256": item["sha256"]}
                for item in capture["keyframes"]]},
        "candidate_result": result,
        "chapter": {"duration_seconds": round(duration(CHAPTER_VIDEO), 3),
            "probe": chapter_probe, "captions_burned_in": True,
            "subtitle_path": CHAPTER_SRT.relative_to(ROOT).as_posix()},
        "refreshed_walkthrough": {"duration_seconds": round(duration(FULL_VIDEO), 3),
            "probe": full_probe, "subtitle_path": FULL_SRT.relative_to(ROOT).as_posix(),
            "base_duration_seconds": round(base_duration, 3)},
        "source_sha256": {path.relative_to(ROOT).as_posix(): sha256(path) for path in source_paths},
        "outputs": {path.relative_to(ROOT).as_posix(): {"sha256": sha256(path), "bytes": path.stat().st_size}
            for path in [*outputs, *sorted(NARRATION_DIR.glob("*")), *sorted(QA_DIR.glob("*.jpg"))]},
        "limits": capture["limits"] + [
            "The long viewport chapter follows one fixed-seed automated detached duel; it is not a human-input playtest.",
            "Narration uses Edge TTS; English full transcript subtitles are available beside the burned-in concise captions.",
        ],
    }
    MANIFEST.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({
        "gameplay_capture_seconds": round(gameplay_duration, 3),
        "narrated_chapter_seconds": round(duration(CHAPTER_VIDEO), 3),
        "full_walkthrough_seconds": round(duration(FULL_VIDEO), 3),
        "viewport_frames": int(capture["viewport_recording"]["frame_count"]),
        "outputs": len(outputs),
        "manifest": MANIFEST.relative_to(ROOT).as_posix(),
    }, indent=2))


if __name__ == "__main__":
    main()
