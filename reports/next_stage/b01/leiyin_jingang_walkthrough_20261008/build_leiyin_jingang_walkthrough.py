from __future__ import annotations

import hashlib
import json
import shutil
import subprocess
from pathlib import Path


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
CAPTURE_DIR = ROOT / "godot/reports/next_stage/b01/leiyin_walkthrough_20261008"
CAPTURE_REPORT = CAPTURE_DIR / "capture_report.json"
BASE_DIR = ROOT / "reports/next_stage/b01/oneshot_walkthrough_2026-10-08"
BASE_VIDEO = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_current.mp4"
BASE_SRT = BASE_DIR / "jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.srt"
ADDENDUM_VIDEO = OUT / "leiyin_jingang_narrated_chapter.mp4"
ADDENDUM_SRT = OUT / "leiyin_jingang_subtitles.srt"
ADDENDUM_ASS = OUT / "leiyin_jingang_burned_captions.ass"
ADDENDUM_AUDIO = OUT / "leiyin_jingang_edge_tts_audio.mp3"
FULL_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-08_full_with_leiyin.mp4"
FULL_SRT = OUT / "jianghu_next_stage_walkthrough_2026-10-08_full_with_leiyin.srt"
MANIFEST = OUT / "evidence_manifest.json"
QA_DIR = OUT / "qa"
VOICE = "en-US-AriaNeural"
RATE = "-6%"
PAUSE_SECONDS = 0.65
FPS = 30

SEGMENTS: list[dict[str, str]] = [
    {
        "image": "01_draft.png",
        "caption": "B01 addendum • detached candidate draft",
        "text": "This chapter adds one source backed Leiyin contact to the longer B zero one walkthrough. Every image comes from Godot's in game viewport.",
    },
    {
        "image": "01_draft.png",
        "caption": "Seed 71904 • five offers • choose three",
        "text": "The fixed seed opens five candidate cards. Chen Yu drafts three from a four slot build, with two copies of each source skill in the candidate deck.",
    },
    {
        "image": "02_action_ready.png",
        "caption": "Four slot control build • Leiyin selected",
        "text": "This trace selects Leiyin Quan and two more cards. The opponent uses Jin'gang's detached source statline. Neither actor enters a world encounter.",
    },
    {
        "image": "03_startup.png",
        "caption": "Leiyin startup • Qi 60 to 50",
        "text": "Chen Yu begins with sixty Qi and spends ten on Leiyin. The mapped action profile is fourteen startup ticks, two active ticks, and seventeen recovery ticks.",
    },
    {
        "image": "03_startup.png",
        "caption": "Speed scaled timing • candidate tuning",
        "text": "Those phases use the selected source speed ratio. They remain starting values for a detached playtest, and this capture does not validate how the timing feels.",
    },
    {
        "image": "04_contact.png",
        "caption": "Tick 14 • deterministic hit roll 2259 / 9900",
        "text": "At tick fourteen the reducer records a hit roll of twenty two fifty nine against ninety nine hundred. Contact deals one HP damage and two candidate poise damage.",
    },
    {
        "image": "04_contact.png",
        "caption": "Leiyin's 95 percent status chance passes",
        "text": "Leiyin's ninety five percent stun chance passes on the preserved deterministic effect stream. The status then meets Jin'gang's separate control toughness gate.",
    },
    {
        "image": "04_contact.png",
        "caption": "First attempt resisted • meter 40 / 100",
        "text": "That first forty point attempt leaves the boss meter at forty of one hundred, so the stun is resisted. This trace does not show later attempts or a completed duel.",
    },
    {
        "image": "05_tick_30.png",
        "caption": "Tick 30 • Qi regeneration 6 / 4",
        "text": "At the selected thirty tick boundary, Chen Yu regenerates six Qi and Jin'gang regenerates four. The source turn boundary does not advance actor random cursors.",
    },
    {
        "image": "05_tick_30.png",
        "caption": "Toughness decay • 40 to 25",
        "text": "The same boundary decays Jin'gang's toughness by fifteen, from forty to twenty five. These are the owner's selected cadence values, not legacy timing equivalence.",
    },
    {
        "image": "05_tick_30.png",
        "caption": "Detached tuning • source geometry still held",
        "text": "The action phases, Qi cadence, toughness meter, and forty and thirty five poise values remain candidate tuning. The open three by three board supplies no source arena geometry.",
    },
    {
        "image": "05_tick_30.png",
        "caption": "B01 entry and B02 remain closed",
        "text": "No world battle, save, reward, or settlement path ran. Keep B zero one entry and B zero two closed until authoritative portal endpoints and inner walls are provided and reviewed.",
    },
]


def run(args: list[str]) -> str:
    result = subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True)
    return result.stdout.strip()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def media_duration(path: Path) -> float:
    return float(run([
        "ffprobe", "-v", "error", "-show_entries", "format=duration",
        "-of", "default=noprint_wrappers=1:nokey=1", str(path),
    ]))


def ffprobe(path: Path) -> dict:
    return json.loads(run([
        "ffprobe", "-v", "error", "-show_entries",
        "format=duration:stream=codec_name,codec_type,width,height,r_frame_rate,sample_rate,channels,pix_fmt",
        "-of", "json", str(path),
    ]))


def srt_time(seconds: float) -> str:
    millis = max(0, round(seconds * 1000))
    hours, remain = divmod(millis, 3_600_000)
    minutes, remain = divmod(remain, 60_000)
    whole, fraction = divmod(remain, 1000)
    return f"{hours:02d}:{minutes:02d}:{whole:02d},{fraction:03d}"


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


def ass_time(seconds: float) -> str:
    centiseconds = max(0, round(seconds * 100))
    hours, remain = divmod(centiseconds, 360_000)
    minutes, remain = divmod(remain, 6_000)
    whole, fraction = divmod(remain, 100)
    return f"{hours}:{minutes:02d}:{whole:02d}.{fraction:02d}"


def prepare_narration() -> tuple[list[dict], float]:
    edge_tts = shutil.which("edge-tts")
    if not edge_tts:
        raise SystemExit("edge-tts is required for the requested narrated chapter.")
    narration_dir = OUT / "narration"
    narration_dir.mkdir(parents=True, exist_ok=True)
    prepared: list[dict] = []
    elapsed = 0.0
    for index, segment in enumerate(SEGMENTS, start=1):
        audio = narration_dir / f"scene_{index:02d}.mp3"
        transcript = narration_dir / f"scene_{index:02d}.txt"
        text = segment["text"]
        if not audio.is_file() or not transcript.is_file() or transcript.read_text(encoding="utf-8") != text:
            run([
                edge_tts, "--voice", VOICE, f"--rate={RATE}", "--text", text,
                "--write-media", str(audio),
            ])
            transcript.write_text(text, encoding="utf-8")
        speech = media_duration(audio)
        duration = speech + PAUSE_SECONDS
        item = {
            **segment,
            "index": index,
            "audio_file": audio,
            "audio_duration_seconds": speech,
            "start_seconds": elapsed,
            "speech_end_seconds": elapsed + speech,
            "end_seconds": elapsed + duration,
        }
        prepared.append(item)
        elapsed += duration
    return prepared, elapsed


def write_subtitles(prepared: list[dict]) -> None:
    srt_blocks: list[str] = []
    ass_events: list[str] = []
    for item in prepared:
        start = float(item["start_seconds"])
        end = float(item["speech_end_seconds"]) + 0.25
        srt_blocks.append(
            f"{item['index']}\n{srt_time(start)} --> {srt_time(end)}\n"
            + "\n".join(wrap_words(str(item["text"])))
        )
        caption = str(item["caption"]).replace("{", "\\{").replace("}", "\\}")
        ass_events.append(
            f"Dialogue: 0,{ass_time(start)},{ass_time(end)},Default,,0,0,0,,"
            f"{{\\an2\\pos(640,675)}}{caption}"
        )
    ADDENDUM_SRT.write_text("\n\n".join(srt_blocks) + "\n", encoding="utf-8")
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
    ADDENDUM_ASS.write_text(header + "\n".join(ass_events) + "\n", encoding="utf-8")


def build_addendum(prepared: list[dict], timeline: float) -> None:
    inputs: list[str] = []
    filters: list[str] = []
    concat_parts: list[str] = []
    for index, item in enumerate(prepared):
        duration = float(item["end_seconds"]) - float(item["start_seconds"])
        image = CAPTURE_DIR / str(item["image"])
        if not image.is_file():
            raise SystemExit(f"Missing Godot viewport capture: {image}")
        inputs.extend(["-loop", "1", "-framerate", str(FPS), "-t", f"{duration:.3f}", "-i", str(image)])
        inputs.extend(["-i", str(item["audio_file"])])
        audio_index = index * 2 + 1
        filters.append(
            f"[{index * 2}:v]fps={FPS},scale=1280:720:flags=neighbor,setsar=1,"
            f"trim=duration={duration:.3f},setpts=PTS-STARTPTS[v{index}]"
        )
        speech = float(item["audio_duration_seconds"])
        filters.append(
            f"[{audio_index}:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
            f"apad=pad_dur={PAUSE_SECONDS},atrim=duration={duration:.3f},"
            f"asetpts=PTS-STARTPTS[a{index}]"
        )
        concat_parts.extend([f"[v{index}]", f"[a{index}]"])
    filters.append(f"{' '.join(concat_parts)}concat=n={len(prepared)}:v=1:a=1[video][audio]")
    ass_relative = ADDENDUM_ASS.relative_to(ROOT).as_posix()
    filters.append(
        f"[video]subtitles=filename={ass_relative}:charenc=UTF-8[captioned]"
    )
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *inputs,
        "-filter_complex", ";".join(filters),
        "-map", "[captioned]", "-map", "[audio]",
        "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuvj420p", "-color_range", "pc",
        "-c:a", "aac", "-b:a", "160k", "-ar", "48000",
        "-movflags", "+faststart", str(ADDENDUM_VIDEO),
    ])
    if abs(media_duration(ADDENDUM_VIDEO) - timeline) > 0.5:
        raise SystemExit("Narrated chapter duration does not match its generated timeline.")


def combine_srt(base_text: str, addendum_text: str, offset: float) -> str:
    import re

    blocks = [block.strip() for block in re.split(r"\n\s*\n", base_text.strip()) if block.strip()]
    appended = [block.strip() for block in re.split(r"\n\s*\n", addendum_text.strip()) if block.strip()]
    for number, block in enumerate(appended, start=len(blocks) + 1):
        lines = block.splitlines()
        start, end = lines[1].split(" --> ", 1)
        lines[0] = str(number)
        lines[1] = f"{srt_time(parse_srt_time(start) + offset)} --> {srt_time(parse_srt_time(end) + offset)}"
        blocks.append("\n".join(lines))
    return "\n\n".join(blocks) + "\n"


def parse_srt_time(value: str) -> float:
    hours, minutes, seconds = value.split(":")
    whole, millis = seconds.split(",")
    return int(hours) * 3600 + int(minutes) * 60 + int(whole) + int(millis) / 1000


def append_to_walkthrough() -> None:
    if not BASE_VIDEO.is_file() or not BASE_SRT.is_file():
        raise SystemExit("The existing full B01 walkthrough and subtitle file are required.")
    temp_concat = OUT / "walkthrough_concat.txt"
    temp_concat.write_text(
        f"file '{BASE_VIDEO.as_posix()}'\nfile '{ADDENDUM_VIDEO.as_posix()}'\n",
        encoding="utf-8",
    )
    copied = subprocess.run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
        "-safe", "0", "-i", str(temp_concat), "-c", "copy", "-movflags", "+faststart",
        str(FULL_VIDEO),
    ], cwd=ROOT, capture_output=True, text=True)
    if copied.returncode != 0:
        filters = (
            "[0:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v0];"
            "[1:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v1];"
            "[0:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo[a0];"
            "[1:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo[a1];"
            "[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]"
        )
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(BASE_VIDEO),
            "-i", str(ADDENDUM_VIDEO), "-filter_complex", filters,
            "-map", "[v]", "-map", "[a]", "-c:v", "libx264", "-preset", "medium",
            "-crf", "19", "-pix_fmt", "yuvj420p", "-color_range", "pc",
            "-c:a", "aac", "-b:a", "160k", "-ar", "48000", "-movflags", "+faststart",
            str(FULL_VIDEO),
        ])
    duration = media_duration(BASE_VIDEO)
    FULL_SRT.write_text(
        combine_srt(BASE_SRT.read_text(encoding="utf-8"), ADDENDUM_SRT.read_text(encoding="utf-8"), duration),
        encoding="utf-8",
    )
    temp_concat.unlink(missing_ok=True)


def capture_qa_frames(prepared: list[dict], timeline: float) -> None:
    QA_DIR.mkdir(parents=True, exist_ok=True)
    times = sorted({
        0.8,
        float(prepared[5]["start_seconds"]) + 1.0,
        float(prepared[8]["start_seconds"]) + 1.0,
        max(0.5, timeline - 1.0),
    })
    for index, when in enumerate(times, start=1):
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-ss", f"{when:.3f}",
            "-i", str(ADDENDUM_VIDEO), "-frames:v", "1", "-q:v", "2",
            str(QA_DIR / f"chapter_frame_{index}.jpg"),
        ])


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    if not capture.get("success") or len(capture.get("frames", [])) != 5:
        raise SystemExit("The Godot viewport capture report is incomplete or unsuccessful.")
    prepared, timeline = prepare_narration()
    write_subtitles(prepared)
    build_addendum(prepared, timeline)
    ADDENDUM_AUDIO.parent.mkdir(parents=True, exist_ok=True)
    audio_args: list[str] = []
    audio_filters: list[str] = []
    labels: list[str] = []
    for index, item in enumerate(prepared):
        audio_args.extend(["-i", str(item["audio_file"])])
        duration = float(item["end_seconds"]) - float(item["start_seconds"])
        audio_filters.append(
            f"[{index}:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
            f"apad=pad_dur={PAUSE_SECONDS},atrim=duration={duration:.3f},asetpts=PTS-STARTPTS[a{index}]"
        )
        labels.append(f"[a{index}]")
    audio_filters.append(f"{' '.join(labels)}concat=n={len(prepared)}:v=0:a=1[narration]")
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *audio_args,
        "-filter_complex", ";".join(audio_filters), "-map", "[narration]",
        "-c:a", "libmp3lame", "-b:a", "160k", str(ADDENDUM_AUDIO),
    ])
    append_to_walkthrough()
    capture_qa_frames(prepared, timeline)

    source_paths = [
        CAPTURE_REPORT,
        ROOT / "godot/reports/next_stage/b01/b01_jingang_leiyin_walkthrough_capture_20261008.gd",
        Path(__file__).resolve(),
        ROOT / "godot/tests/unit/test_rt_b01_jingang_leiyin_contact.gd",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/rulesets.json",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/skills.json",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/decks.json",
        ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/scenarios.json",
        BASE_VIDEO,
        BASE_SRT,
    ]
    output_paths = [ADDENDUM_VIDEO, ADDENDUM_SRT, ADDENDUM_AUDIO, ADDENDUM_ASS, FULL_VIDEO, FULL_SRT]
    outputs = {
        str(path.relative_to(ROOT)).replace("\\", "/"): {
            "sha256": sha256(path),
            "bytes": path.stat().st_size,
        }
        for path in output_paths
    }
    manifest = {
        "schema": "jianghu.b01.leiyin_jingang_walkthrough_evidence.v1",
        "generated_date": "2026-10-08",
        "narration": {"service": "Edge TTS", "voice": VOICE, "rate": RATE},
        "capture": {"mode": capture.get("execution_mode"), "seed": capture.get("seed"),
            "frame_count": len(capture["frames"]), "report_sha256": sha256(CAPTURE_REPORT)},
        "chapter": {"duration_seconds": round(media_duration(ADDENDUM_VIDEO), 3),
            "probe": ffprobe(ADDENDUM_VIDEO), "captions_burned_in": True,
            "full_transcript_subtitle": str(ADDENDUM_SRT.relative_to(ROOT)).replace("\\", "/")},
        "refreshed_walkthrough": {"duration_seconds": round(media_duration(FULL_VIDEO), 3),
            "probe": ffprobe(FULL_VIDEO), "subtitle_path": str(FULL_SRT.relative_to(ROOT)).replace("\\", "/"),
            "base_duration_seconds": round(media_duration(BASE_VIDEO), 3)},
        "source_sha256": {
            str(path.relative_to(ROOT)).replace("\\", "/"): sha256(path) for path in source_paths
        },
        "outputs": outputs,
        "limits": [
            "The appended chapter is a narrated sequence of Godot in-game viewport captures from one fixed-seed detached trace.",
            "The pre-existing long walkthrough remains the source of continuous live-route footage; this chapter is not a human-input playtest.",
            "No world battle, persistent save, settlement, or reward path ran.",
            "The 3x3 board and selected timing, Qi, poise, and toughness cadence are candidate values; source portal endpoints and inner walls remain unavailable.",
        ],
    }
    MANIFEST.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({
        "chapter_duration_seconds": manifest["chapter"]["duration_seconds"],
        "full_duration_seconds": manifest["refreshed_walkthrough"]["duration_seconds"],
        "manifest": str(MANIFEST.relative_to(ROOT)).replace("\\", "/"),
        "output_count": len(outputs),
    }, indent=2))


if __name__ == "__main__":
    main()
