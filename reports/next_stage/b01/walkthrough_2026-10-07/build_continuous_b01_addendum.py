from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import shutil
import subprocess
import textwrap
from pathlib import Path


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
REPORT = ROOT / "godot/reports/next_stage/b01/b01_continuous_capture_report_20261007.json"
MANIFEST = OUT / "evidence_manifest.json"
NARRATION_DIR = OUT / "narration"
SAMPLES_DIR = OUT / "continuous_b01_samples"
FPS = 15
VOICE = "en-US-AriaNeural"
RATE = "-6%"
PAUSE_SECONDS = 0.8
OUTPUT_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-07_continuous_b01_addendum.mp4"
OUTPUT_AUDIO = OUT / "continuous_b01_narration.mp3"
OUTPUT_SRT = OUT / "continuous_b01_subtitles.srt"
OUTPUT_ASS = OUT / "continuous_b01_subtitles.ass"
BASE_LIVE_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-07_live_route_hybrid.mp4"
FULL_LIVE_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-07_live_route_continuous_b01.mp4"
FULL_LIVE_SRT = OUT / "jianghu_next_stage_walkthrough_2026-10-07_live_route_continuous_b01.srt"

SEGMENTS = [
    {
        "chapter": "Detached arena and objective",
        "caption": "B01 detached duel • defeat objective • two-cell source encounter",
        "narration": "This is a continuous Godot viewport recording of the B zero one sparring candidate. The reducer owns the fight state. The two actors start on a compact three by three board; the old encounter records zone contacts, while its cell-level alley width remains open.",
    },
    {
        "chapter": "Opening cards and poise tuning",
        "caption": "Two copies per source skill • poise 40 and 35 are test values",
        "narration": "The opening deck carries two copies of each source skill. Chen Yu's control set and the rival's two-skill set produce their own offers. Poise begins at forty and thirty-five for this experiment; those values are not world-character stats.",
    },
    {
        "chapter": "Leiyin at speed eleven",
        "caption": "Leiyin • speed 11 • 18 startup, 3 active, 21 recovery ticks",
        "narration": "The first trace uses Leiyin with Chen Yu's source-derived speed of eleven. The selected speed-ratio rule gives this card eighteen startup, three active, and twenty-one recovery ticks. That cycle is a starting tuning, shown here at the sixty tick per second simulation cadence.",
    },
    {
        "chapter": "Hit, shield, and hard control",
        "caption": "Seeded source hit gate • sixty-tick stun candidate • shield remains authoritative",
        "narration": "A fixed seed drives the source skill hit chance through the existing actor-local random stream. On contact, the reducer applies fixed-median damage divided by five, then the defender's shield, poise loss, and the sixty-tick stun candidate. This is one success trace, not a hit-rate sample.",
    },
    {
        "chapter": "Baseline trace reset",
        "caption": "Baseline attempts: Chen Yu speed 14 • rival speed 13 • reset after terminal results",
        "narration": "The viewport resets into the baseline setup. Chen Yu uses source speed fourteen and the rival uses thirteen. When a baseline attempt reaches its terminal result, this recording restarts it with a new explicit seed. Speed changes cycle length, not initiative; cooldowns count future actor windows.",
    },
    {
        "chapter": "Movement and projectile spacing",
        "caption": "One-cell retreat creates two cells of separation",
        "narration": "The player retreats one board cell. Movement and attacks are reducer commands, and the presentation follows the committed cells. The two-cell opening keeps the selected real-time cell-range rule visible during the next exchange.",
    },
    {
        "chapter": "Liuye range and contact",
        "caption": "Liuye's three-cell range reaches across the two-cell gap",
        "narration": "Liuye can start across this gap under the selected real-time range mapping. Its projectile resolves through the same deterministic contact and hit pipeline. The actors then reapproach so the melee cards can test adjacent contact.",
    },
    {
        "chapter": "Chill and periodic draft",
        "caption": "Hantan delays a future action window • the next draft opens at tick 600",
        "narration": "Hantan maps chill to a delay on the target's next action window. Every six hundred logical ticks, the detached reducer opens another draft; the capture pauses briefly so the offers can be read before scripted selections are committed.",
    },
    {
        "chapter": "Evidence limits",
        "caption": "Continuous in-game capture • scripted commands • no world entry or settlement",
        "narration": "This is continuous in-game footage with Edge text-to-speech narration and burned-in English captions. Commands are scripted for repeatability. The take shows one speed-eleven control trace and three baseline attempts with separate explicit seeds. It does not claim human timing acceptance, balance, world battle entry, saving, settlement, or rewards.",
    },
]


def run(args: list[str], cwd: Path = OUT) -> str:
    completed = subprocess.run(args, cwd=cwd, check=True, text=True, capture_output=True)
    return completed.stdout.strip()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def probe_duration(path: Path) -> float:
    return float(run([
        "ffprobe", "-v", "error", "-show_entries", "format=duration",
        "-of", "default=noprint_wrappers=1:nokey=1", str(path),
    ]))


def srt_time(seconds: float) -> str:
    millis = max(0, int(round(seconds * 1000)))
    hours, remainder = divmod(millis, 3_600_000)
    minutes, remainder = divmod(remainder, 60_000)
    whole, milliseconds = divmod(remainder, 1000)
    return f"{hours:02d}:{minutes:02d}:{whole:02d},{milliseconds:03d}"


def ass_time(seconds: float) -> str:
    centiseconds = max(0, int(round(seconds * 100)))
    hours, remainder = divmod(centiseconds, 360_000)
    minutes, remainder = divmod(remainder, 6_000)
    whole, fraction = divmod(remainder, 100)
    return f"{hours}:{minutes:02d}:{whole:02d}.{fraction:02d}"


def prepare_audio() -> list[dict[str, object]]:
    edge_tts = shutil.which("edge-tts")
    if not edge_tts:
        raise SystemExit("edge-tts is required to prepare the narrated walkthrough.")
    NARRATION_DIR.mkdir(parents=True, exist_ok=True)
    prepared: list[dict[str, object]] = []
    for index, segment in enumerate(SEGMENTS, start=1):
        audio = NARRATION_DIR / f"continuous_b01_{index:02d}.mp3"
        text_path = NARRATION_DIR / f"continuous_b01_{index:02d}.txt"
        narration = str(segment["narration"])
        if not audio.is_file() or not text_path.is_file() \
                or text_path.read_text(encoding="utf-8") != narration:
            run([
                edge_tts, "--voice", VOICE, f"--rate={RATE}", "--text", narration,
                "--write-media", str(audio),
            ])
            text_path.write_text(narration, encoding="utf-8")
        duration = probe_duration(audio)
        prepared.append({
            "index": index,
            "chapter": segment["chapter"],
            "caption": segment["caption"],
            "narration": narration,
            "audio_file": str(audio.relative_to(OUT)).replace("\\", "/"),
            "audio_duration_seconds": round(duration, 3),
            "segment_seconds": round(duration + PAUSE_SECONDS, 3),
        })
    total = sum(float(item["segment_seconds"]) for item in prepared)
    print(json.dumps({"voice": VOICE, "rate": RATE, "segments": prepared,
                      "total_seconds": round(total, 3)}, ensure_ascii=True, indent=2))
    return prepared


def build_video(prepared: list[dict[str, object]]) -> None:
    if not REPORT.is_file():
        raise SystemExit(f"Godot capture report is missing: {REPORT}")
    capture = json.loads(REPORT.read_text(encoding="utf-8"))
    if not capture.get("ok"):
        raise SystemExit("Godot continuous capture report did not pass.")
    capture["limitations"][2] = (
        "One speed-11 control trace and repeated speed-14 baseline attempts are separate detached traces in one continuous recording."
    )
    capture["scenario_summary"] = (
        "The 180-second take contains one control trace and three baseline attempts; two baseline attempts reached terminal results and restarted with new explicit seeds."
    )
    REPORT.write_text(json.dumps(capture, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    frame_dir = Path(str(capture["capture_frame_directory"]))
    frames = sorted(frame_dir.glob("frame_*.jpg"))
    expected_frames = int(capture.get("capture_frame_count", 0))
    if len(frames) != expected_frames or expected_frames < 100:
        raise SystemExit("Frame directory count is incomplete or too short for a walkthrough.")
    audio_seconds = sum(float(item["audio_duration_seconds"]) + PAUSE_SECONDS for item in prepared)
    required_frames = math.ceil(audio_seconds * FPS)
    if len(frames) < required_frames:
        raise SystemExit(
            f"Godot capture is too short: {len(frames)}/{required_frames} frames for narration."
        )

    srt_blocks: list[str] = []
    ass_events: list[str] = []
    timeline = 0.0
    for item in prepared:
        end = timeline + float(item["audio_duration_seconds"])
        caption = str(item["caption"])
        transcript = "\n".join(textwrap.wrap(str(item["narration"]), width=82))
        srt_blocks.append(
            f"{item['index']}\n{srt_time(timeline)} --> {srt_time(end + 0.3)}\n{transcript}\n"
        )
        caption_text = r"\N".join(textwrap.wrap(caption, width=92))
        ass_events.append(
            f"Dialogue: 0,{ass_time(timeline)},{ass_time(end + 0.3)},Default,,0,0,0,,"
            f"{{\\an2\\pos(640,600)}}{caption_text}"
        )
        timeline += float(item["segment_seconds"])
    OUTPUT_SRT.write_text("\n".join(srt_blocks), encoding="utf-8")
    ass_header = """[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 720
ScaledBorderAndShadow: yes
WrapStyle: 2

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Arial,18,&H00FFFFFF,&H000000FF,&H00000000,&H66000000,0,0,3,0,0,2,64,64,0,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    OUTPUT_ASS.write_text(ass_header + "\n".join(ass_events) + "\n", encoding="utf-8")

    audio_inputs: list[str] = []
    filter_parts: list[str] = []
    for index, item in enumerate(prepared):
        audio_inputs += ["-i", str(OUT / str(item["audio_file"]))]
        duration = float(item["audio_duration_seconds"])
        filter_parts.append(
            f"[{index}:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
            f"apad=pad_dur={PAUSE_SECONDS},atrim=duration={duration + PAUSE_SECONDS:.3f},"
            f"asetpts=PTS-STARTPTS[a{index}]"
        )
    concat_labels = "".join(f"[a{i}]" for i in range(len(prepared)))
    filter_parts.append(f"{concat_labels}concat=n={len(prepared)}:v=0:a=1[narration]")
    audio_filter = ";".join(filter_parts)
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *audio_inputs,
        "-filter_complex", audio_filter, "-map", "[narration]", "-c:a", "libmp3lame",
        "-b:a", "160k", str(OUTPUT_AUDIO),
    ])

    filter_graph = (
        f"[0:v]fps=30,trim=duration={timeline:.3f},setpts=PTS-STARTPTS,"
        "scale=1280:720:flags=neighbor,setsar=1,"
        "subtitles=filename=reports/next_stage/b01/walkthrough_2026-10-07/continuous_b01_subtitles.ass[v]"
    )
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
        "-framerate", str(FPS), "-start_number", "1", "-i",
        str(frame_dir / "frame_%06d.jpg"), "-i", str(OUTPUT_AUDIO),
        "-filter_complex", filter_graph, "-map", "[v]", "-map", "1:a:0",
        "-t", f"{timeline:.3f}", "-r", "30", "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-ar", "48000",
        "-movflags", "+faststart", str(OUTPUT_VIDEO),
    ], cwd=ROOT)

    if not BASE_LIVE_VIDEO.is_file():
        raise SystemExit(f"The source full walkthrough is missing: {BASE_LIVE_VIDEO}")
    concat_path = OUT / "continuous_b01_full_concat.txt"
    concat_path.write_text(
        "".join(f"file '{path.as_posix()}'\n" for path in [BASE_LIVE_VIDEO, OUTPUT_VIDEO]),
        encoding="utf-8",
    )
    try:
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
            "-safe", "0", "-i", str(concat_path), "-c", "copy", "-movflags", "+faststart",
            str(FULL_LIVE_VIDEO),
        ])
    except subprocess.CalledProcessError:
        video_filter = (
            "[0:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v0];"
            "[1:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v1];"
            "[0:a]aresample=48000[a0];[1:a]aresample=48000[a1];"
            "[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]"
        )
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(BASE_LIVE_VIDEO),
            "-i", str(OUTPUT_VIDEO), "-filter_complex", video_filter,
            "-map", "[v]", "-map", "[a]", "-c:v", "libx264", "-preset", "medium",
            "-crf", "19", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k",
            "-ar", "48000", "-movflags", "+faststart", str(FULL_LIVE_VIDEO),
        ])
    base_srt = OUT / "jianghu_next_stage_walkthrough_2026-10-07_live_route_hybrid.srt"
    FULL_LIVE_SRT.write_text(
        _combine_srt(base_srt.read_text(encoding="utf-8"),
                     OUTPUT_SRT.read_text(encoding="utf-8"),
                     probe_duration(BASE_LIVE_VIDEO)),
        encoding="utf-8",
    )

    SAMPLES_DIR.mkdir(exist_ok=True)
    sample_positions = [0, max(1, expected_frames // 4), max(2, expected_frames // 2),
                        max(3, (expected_frames * 3) // 4), expected_frames - 1]
    sample_records: list[dict[str, object]] = []
    for sample_index, frame_index in enumerate(sample_positions, start=1):
        source = frames[min(max(frame_index, 0), len(frames) - 1)]
        target = SAMPLES_DIR / f"continuous_b01_sample_{sample_index:02d}.jpg"
        shutil.copy2(source, target)
        sample_records.append({
            "path": str(target.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(target),
            "capture_frame_index": source.name,
        })

    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    source_paths = [
        "godot/reports/next_stage/b01/b01_continuous_walkthrough_capture.gd",
        "godot/reports/next_stage/b01/b01_continuous_walkthrough_capture.tscn",
        "godot/labs/combat_rt_lab/runtime/rt_battle_step.gd",
        "godot/labs/combat_rt_lab/runtime/rt_battle_factory.gd",
        "godot/labs/combat_rt_lab/presentation/battle_session.gd",
        "godot/labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/rulesets.json",
        "godot/labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/skills.json",
        "godot/labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/decks.json",
        "godot/labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/scenarios.json",
        "godot/reports/next_stage/b01/b01_beiming_speed_contact_capture_probe.gd",
        "godot/reports/next_stage/b01/b01_beiming_speed_contact_capture_probe.tscn",
        "godot/tests/unit/test_world_sparring_mapper.gd",
    ]
    addendum = {
        "path": str(OUTPUT_VIDEO.relative_to(ROOT)).replace("\\", "/"),
        "sha256": sha256(OUTPUT_VIDEO),
        "duration_seconds": round(probe_duration(OUTPUT_VIDEO), 3),
        "subtitle_path": str(OUTPUT_SRT.relative_to(ROOT)).replace("\\", "/"),
        "subtitle_sha256": sha256(OUTPUT_SRT),
        "audio_path": str(OUTPUT_AUDIO.relative_to(ROOT)).replace("\\", "/"),
        "audio_sha256": sha256(OUTPUT_AUDIO),
        "capture_report": str(REPORT.relative_to(ROOT)).replace("\\", "/"),
        "capture_report_sha256": sha256(REPORT),
        "current_checkout": {
            "branch": run(["git", "branch", "--show-current"], cwd=ROOT),
            "head": run(["git", "rev-parse", "HEAD"], cwd=ROOT),
        },
        "capture_frame_count": expected_frames,
        "capture_reported_seconds": capture.get("wall_capture_seconds"),
        "nominal_capture_fps": FPS,
        "narration_engine": "Microsoft Edge TTS via edge-tts",
        "voice": VOICE,
        "rate": RATE,
        "continuous_in_game_viewport_capture": True,
        "source_hashes": {path: sha256(ROOT / path) for path in source_paths},
        "sample_frames": sample_records,
        "scenario_records": capture.get("scenario_records", []),
        "event_counts": capture.get("event_counts", {}),
        "source_speed_evidence": {
            "path": "godot/reports/next_stage/b01/b01_beiming_speed_contact_20261007.json",
            "sha256": sha256(ROOT / "godot/reports/next_stage/b01/b01_beiming_speed_contact_20261007.json"),
        },
        "limitations": capture.get("limitations", []),
        "narration_segments": prepared,
    }
    manifest["continuous_b01_addendum"] = addendum
    manifest["live_route_continuous_b01_walkthrough"] = {
        "path": str(FULL_LIVE_VIDEO.relative_to(ROOT)).replace("\\", "/"),
        "sha256": sha256(FULL_LIVE_VIDEO),
        "duration_seconds": round(probe_duration(FULL_LIVE_VIDEO), 3),
        "subtitle_path": str(FULL_LIVE_SRT.relative_to(ROOT)).replace("\\", "/"),
        "subtitle_sha256": sha256(FULL_LIVE_SRT),
        "base_walkthrough": str(BASE_LIVE_VIDEO.relative_to(ROOT)).replace("\\", "/"),
        "addendum": str(OUTPUT_VIDEO.relative_to(ROOT)).replace("\\", "/"),
        "continuous_b01_start_seconds": round(probe_duration(BASE_LIVE_VIDEO), 3),
    }
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(addendum, ensure_ascii=True, indent=2))


def _combine_srt(base_srt: str, addendum_srt: str, offset: float) -> str:
    base_blocks = [block for block in re.split(r"\n\s*\n", base_srt.strip()) if block]
    addendum_blocks = [block for block in re.split(r"\n\s*\n", addendum_srt.strip()) if block]
    combined = list(base_blocks)
    first_number = len(base_blocks) + 1
    for index, block in enumerate(addendum_blocks, start=first_number):
        lines = block.splitlines()
        if len(lines) < 3 or " --> " not in lines[1]:
            continue
        start, end = lines[1].split(" --> ", maxsplit=1)
        lines[0] = str(index)
        lines[1] = f"{srt_time(_parse_srt_time(start) + offset)} --> {srt_time(_parse_srt_time(end) + offset)}"
        combined.append("\n".join(lines))
    return "\n\n".join(combined) + "\n"


def _parse_srt_time(value: str) -> float:
    hours, minutes, seconds = value.split(":")
    whole, millis = seconds.split(",")
    return int(hours) * 3600 + int(minutes) * 60 + int(whole) + int(millis) / 1000


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--prepare-audio", action="store_true", help="Generate and measure Edge-TTS narration only.")
    parser.add_argument("--build-video", action="store_true", help="Assemble captured Godot frames, audio and captions.")
    args = parser.parse_args()
    prepared = prepare_audio()
    if args.build_video:
        build_video(prepared)
    elif not args.prepare_audio:
        print("Use --prepare-audio to measure narration or --build-video after the Godot capture.")


if __name__ == "__main__":
    main()
